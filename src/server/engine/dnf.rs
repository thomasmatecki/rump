//! The engine that normalizes each expression to disjunctive normal form and
//! indexes its conjunctions, after "Indexing Boolean Expressions" (VLDB
//! 2009). See [`ConjunctionIndex`].

use std::sync::RwLock;

use crate::core::document::Document;
use crate::core::expr::ast::BooleanExpr;
use crate::core::expr::normalize::DisjunctiveNormalForm;
use crate::core::index::ConjunctionIndex;
use crate::core::schema::FieldId;
use crate::server::{read, write};

use super::{Engine, IdAssignment, InvalidExpression};

/// One `INSERT` stores one document but may add several conjunctions, all
/// pointing back at it.
///
/// Documents live outside the lock, in an append-only vector whose
/// elements never move, so a match's result points at them without
/// holding the lock: a `MATCH` holds the read lock only while it matches,
/// not while its reply is encoded. An insert normalizes its expression and
/// stores its document before taking any lock, and takes the write lock
/// only to index the conjunctions.
// TODO(#59): snapshot reads, so a `MATCH` never waits for an `INSERT`.
#[derive(Default)]
pub struct DnfEngine {
    /// Addressed by document id. Never shrinks, and a push never moves
    /// what's there, so `&Document`s stay valid for the engine's life.
    /// That's why it's a `boxcar::Vec`: it grows by adding buckets, never
    /// by reallocating, so a push needs only `&self`. A `std` `Vec` moves
    /// its elements when it grows, so a match's references would need the
    /// lock held until they're dropped (#57).
    documents: boxcar::Vec<Document>,
    /// What the lock guards.
    state: RwLock<State>,
}

#[derive(Default)]
struct State {
    index: ConjunctionIndex<FieldId>,
    /// Addressed by conjunction id; the document each conjunction maps to.
    owners: Vec<usize>,
}

impl DnfEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// `expr` in disjunctive normal form, the conjunctions `insert`
    /// indexes. Fails if it expands to more than
    /// [`MAX_CONJUNCTIONS`](crate::core::expr::normalize::MAX_CONJUNCTIONS).
    /// Reads nothing the engine holds, so it runs before any lock.
    #[tracing::instrument(level = "trace", skip_all, err(level = "trace"))]
    fn normalize(
        expr: BooleanExpr<FieldId>,
    ) -> Result<DisjunctiveNormalForm<FieldId>, InvalidExpression> {
        // Converting consumes `expr`, so its shape is taken first, and only
        // if the event will be logged.

        let shape =
            tracing::enabled!(tracing::Level::TRACE).then(|| expr.shape());

        let dnf = DisjunctiveNormalForm::try_from(expr)
            .map_err(|e| InvalidExpression(e.to_string()))?;

        if let Some(shape) = shape {
            tracing::trace!(
                expr = %shape,
                dnf.conjunctions = dnf.len(),
                dnf.terms = dnf.iter().map(|c| c.terms().len()).sum::<usize>(),
                "normalized"
            );
        }

        Ok(dnf)
    }
}

impl Engine for DnfEngine {
    const NAME: &'static str = "dnf";

    /// Normalizes `expr`, then indexes each of its conjunctions, all
    /// pointing back at `document`. Fails if `expr` expands to more than
    /// [`MAX_CONJUNCTIONS`](crate::core::expr::normalize::MAX_CONJUNCTIONS),
    /// or has more than
    /// [`MAX_TERMS_PER_KEY`](crate::core::index::MAX_TERMS_PER_KEY)
    /// `∈` terms on one field in a conjunction.
    #[tracing::instrument(
        name = "dnf.insert",
        level = "debug",
        skip_all,
        err(level = "debug")
    )]
    fn insert(
        &self,
        expr: BooleanExpr<FieldId>,
        document: Document,
    ) -> Result<(), InvalidExpression> {
        // The costly step, before the lock.
        let dnf = Self::normalize(expr)?;

        // No match sees the document until a conjunction points at it, and
        // those are only added under the write lock below. Concurrent
        // inserts get ids in the order they push.
        let doc_id = self.documents.push(document);

        let mut state = write(&self.state);

        let count = dnf.len();

        for conjunction in dnf {
            let conj_id = state.index.insert(conjunction);
            debug_assert_eq!(conj_id, state.owners.len());
            state.owners.push(doc_id);
        }

        tracing::debug!(dnf.conjunction_count = count, doc_id, "inserted");

        Ok(())
    }

    /// Matches under the read lock, which the span covers: the index's
    /// iterator is lazy, so the matching runs in the `collect`.
    #[tracing::instrument(
        name = "dnf.match",
        level = "trace",
        skip_all,
        fields(pairs = assignment.len())
    )]
    fn match_(&self, assignment: &IdAssignment<'_>) -> Vec<&Document> {
        let mut doc_ids: Vec<_> = {
            let state = read(&self.state);
            state
                .index
                .match_iter(assignment)
                .map(|conj_id| state.owners[conj_id])
                .collect()
        };
        doc_ids.sort_unstable();
        doc_ids.dedup();

        tracing::trace!(
            doc_count = doc_ids.len(),
            "{}",
            if doc_ids.is_empty() {
                "no match"
            } else {
                "matched"
            }
        );

        doc_ids.into_iter().map(|id| &self.documents[id]).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::*;
    use crate::core::assignment::KeyValue;
    use crate::core::expr::ast::ExprBuilder;
    use crate::core::term::Term;
    use crate::core::value::{Value, ValueRef};

    const A: FieldId = FieldId::new(0);

    /// `a = n`, storing `{n=n}`.
    fn insert(engine: &DnfEngine, n: i64) {
        let mut expr = ExprBuilder::<FieldId>::new();
        expr.term(Term {
            key: A,
            negated: false,
            values: vec![Value::Integer(n)],
            ranges: Vec::new(),
        });
        let document =
            Document::new(vec![("n".into(), Value::Integer(n))]).unwrap();
        engine.insert(expr.finish().unwrap(), document).unwrap();
    }

    fn a_is(n: i64) -> [KeyValue<'static, FieldId>; 1] {
        [KeyValue::new(A, ValueRef::Integer(n))]
    }

    /// A match's documents outlive the lock: they stay valid, and unchanged,
    /// while inserts grow the engine, even from another thread.
    #[test]
    fn a_result_outlives_later_inserts() {
        let engine = DnfEngine::new();
        insert(&engine, 7);
        let found = engine.match_(&a_is(7));

        thread::scope(|s| {
            s.spawn(|| (0..10_000).for_each(|n| insert(&engine, 100 + n)));
        });

        assert_eq!(found.len(), 1);
        assert_eq!(found[0].get("n"), Some(&Value::Integer(7)));
        assert_eq!(engine.match_(&a_is(5_000)).len(), 1);
    }

    /// Matches and inserts on one engine from many threads at once, with
    /// each insert seen by the matches after it.
    #[test]
    fn matches_and_inserts_run_together() {
        let engine = DnfEngine::new();
        thread::scope(|s| {
            for t in 0..4 {
                let engine = &engine;
                s.spawn(move || {
                    for i in 0..500 {
                        let n = t * 1_000 + i;
                        insert(engine, n);
                        assert_eq!(engine.match_(&a_is(n)).len(), 1);
                    }
                });
            }
        });
        assert_eq!(engine.documents.count(), 2_000);
    }
}

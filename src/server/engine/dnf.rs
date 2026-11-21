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

use super::{Engine, FieldAssignment, InvalidExpression};

/// One `INSERT` stores one document but may add several conjunctions, all
/// pointing back at it.
///
/// Matches share a read lock. An insert normalizes its expression before
/// taking any lock, alongside matches and other inserts, and takes the
/// write lock only to append the result.
// TODO(#59): snapshot reads, so a `MATCH` never waits for an `INSERT`.
#[derive(Default)]
pub struct DnfEngine {
    state: RwLock<State>,
}

/// What the lock guards.
#[derive(Default)]
struct State {
    index: ConjunctionIndex<FieldId>,
    // TODO(#57): store documents where they never move, so a match's
    // result needn't borrow the engine's lock.
    documents: Vec<Document>,
    /// Addressed by conjunction id; the document each conjunction maps to.
    owners: Vec<usize>,
}

impl DnfEngine {
    pub fn new() -> Self {
        Self::default()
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
    fn insert(
        &self,
        expr: BooleanExpr<FieldId>,
        document: Document,
    ) -> Result<(), InvalidExpression> {
        // The costly step, before the lock: it reads nothing the engine
        // holds.
        let dnf = DisjunctiveNormalForm::try_from(expr)
            .map_err(|e| InvalidExpression(e.to_string()))?;

        let mut state = write(&self.state);
        let doc_id = state.documents.len();
        state.documents.push(document);
        for conjunction in dnf {
            let conj_id = state.index.insert(conjunction);
            debug_assert_eq!(conj_id, state.owners.len());
            state.owners.push(doc_id);
        }
        Ok(())
    }

    fn match_<R>(
        &self,
        assignment: &FieldAssignment<'_>,
        f: impl FnOnce(Vec<&Document>) -> R,
    ) -> R {
        let state = read(&self.state);
        let mut doc_ids: Vec<_> = state
            .index
            .match_iter(assignment)
            .map(|conj_id| state.owners[conj_id])
            .collect();
        doc_ids.sort_unstable();
        doc_ids.dedup();

        let documents = doc_ids.into_iter().map(|id| &state.documents[id]);
        // TODO(#57): release the lock before `f` encodes the reply.
        f(documents.collect())
    }
}

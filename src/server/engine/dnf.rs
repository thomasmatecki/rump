//! The engine that normalizes each expression to disjunctive normal form and
//! indexes its conjunctions, after "Indexing Boolean Expressions" (VLDB
//! 2009). See [`ConjunctionIndex`].

use crate::core::assignment::Assignment;
use crate::core::document::Document;
use crate::core::expr::ast::BooleanExpr;
use crate::core::expr::normalize::DisjunctiveNormalForm;
use crate::core::index::ConjunctionIndex;

use super::{Engine, InvalidExpression};

/// One `INSERT` stores one document but may add several conjunctions, all
/// pointing back at it.
pub struct DnfEngine {
    index: ConjunctionIndex,
    documents: Vec<Document>,
    /// Addressed by conjunction id; the document each conjunction maps to.
    owners: Vec<usize>,
}

impl DnfEngine {
    pub fn new() -> Self {
        Self {
            index: ConjunctionIndex::new(),
            documents: Vec::new(),
            owners: Vec::new(),
        }
    }
}

impl Default for DnfEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine for DnfEngine {
    type Prepared = DisjunctiveNormalForm;

    /// Normalizes `expr`. Fails if it expands to more than
    /// [`MAX_CONJUNCTIONS`](crate::core::expr::normalize::MAX_CONJUNCTIONS).
    fn prepare(
        &self,
        expr: BooleanExpr,
    ) -> Result<DisjunctiveNormalForm, InvalidExpression> {
        DisjunctiveNormalForm::try_from(expr)
            .map_err(|e| InvalidExpression(e.to_string()))
    }

    /// Returns how many conjunctions the expression expanded to.
    fn insert(
        &mut self,
        dnf: DisjunctiveNormalForm,
        document: Document,
    ) -> usize {
        let doc_id = self.documents.len();
        self.documents.push(document);
        let count = dnf.len();
        for conjunction in dnf {
            let conj_id = self.index.insert(conjunction);
            debug_assert_eq!(conj_id, self.owners.len());
            self.owners.push(doc_id);
        }
        count
    }

    fn match_(&self, assignment: &Assignment<'_>) -> Vec<&Document> {
        let mut doc_ids: Vec<_> = self
            .index
            .match_iter(assignment)
            .map(|conj_id| self.owners[conj_id])
            .collect();
        doc_ids.sort_unstable();
        doc_ids.dedup();

        doc_ids.into_iter().map(|id| &self.documents[id]).collect()
    }
}

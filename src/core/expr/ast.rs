//! The expression tree, shared by the grammar and normalization.

use crate::core::term::Term;

/// An expression as parsed: its tree, and what the tree is known to contain.
/// The tree is private to [`expr`](crate::core::expr): outside it, an
/// expression is only parsed, read for its metadata, and normalized.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct BooleanExpr {
    root: ExprNode,
    /// Every attribute the expression names, sorted, each once.
    attributes: Vec<String>,
}

impl BooleanExpr {
    /// Wraps `root`, collecting its attributes in one walk.
    pub(super) fn new(root: ExprNode) -> Self {
        let mut attributes = Vec::new();
        root.collect_attributes(&mut attributes);
        attributes.sort_unstable();
        attributes.dedup();
        BooleanExpr { root, attributes }
    }

    pub(super) fn into_root(self) -> ExprNode {
        self.root
    }

    /// Every attribute the expression names, as written, sorted, each once.
    /// Includes attributes that normalization may later drop, such as both
    /// sides of `a=1 OR NOT a=1`.
    pub fn attributes(&self) -> &[String] {
        &self.attributes
    }
}

/// Expression tree as parsed. The grammar extends a chain like `a OR b OR c`
/// into one n-ary node, so depth grows only with parentheses and `NOT`.
#[derive(Debug, PartialEq, Eq, Clone)]
pub(super) enum ExprNode {
    Term(Term),
    Not(Box<ExprNode>),
    And(Vec<ExprNode>),
    Or(Vec<ExprNode>),
}

impl ExprNode {
    fn collect_attributes(&self, out: &mut Vec<String>) {
        match self {
            ExprNode::Term(t) => out.push(t.key.clone()),
            ExprNode::Not(e) => e.collect_attributes(out),
            ExprNode::And(es) | ExprNode::Or(es) => {
                es.iter().for_each(|e| e.collect_attributes(out))
            }
        }
    }
}

impl From<Term> for ExprNode {
    fn from(t: Term) -> Self {
        ExprNode::Term(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::core::assignment::Value;

    #[test]
    fn node_from_term() {
        let t0 = Term::is_in("age", vec![Value::Integer(3)]);
        let node: ExprNode = t0.clone().into();
        assert_eq!(node, ExprNode::Term(t0));
    }

    #[test]
    fn attributes_are_sorted_and_unique() {
        let term = |key: &str| Term::is_in(key, vec![Value::Integer(1)]).into();
        let expr = BooleanExpr::new(ExprNode::Or(vec![
            ExprNode::Not(Box::new(ExprNode::And(vec![
                term("state"),
                term("age"),
            ]))),
            term("age"),
        ]));
        assert_eq!(expr.attributes(), ["age", "state"]);
    }
}

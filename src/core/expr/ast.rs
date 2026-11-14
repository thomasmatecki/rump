//! The expression tree, shared by the grammar and normalization.

use crate::core::term::Term;

/// An expression as parsed: its tree, and what the tree is known to contain.
/// The tree is private to [`expr`](crate::core::expr): outside it, an
/// expression is only parsed, read for its metadata, and normalized.
///
/// The tree is flat, one vector however many operators it has. `ops` holds
/// it in post-order, each operator after its operands, with the terms in
/// place. `NOT (a AND b) OR c` is
///
/// ```text
/// [Term(a), Term(b), And(2), Not, Term(c), Or(2)]
/// ```
///
/// Read from the end, that is the tree top-down: the root, then each
/// operand's subtree, right to left.
#[derive(Debug, Default, PartialEq, Eq, Clone)]
pub struct BooleanExpr {
    ops: Vec<Op>,
    /// One index into `ops` per attribute, of a term naming it, sorted by
    /// name.
    attributes: Vec<u32>,
}

/// One node of a [`BooleanExpr`], in post-order. An operator's operands are
/// the subtrees just before it. The grammar extends a chain like
/// `a OR b OR c` into one n-ary `Or(3)`.
#[derive(Debug, PartialEq, Eq, Clone)]
pub(super) enum Op {
    Term(Term),
    /// Negates the subtree before it.
    Not,
    /// The conjunction of the subtrees before it.
    And(u32),
    /// The disjunction of the subtrees before it.
    Or(u32),
}

impl Op {
    /// The term of an `Op::Term`.
    ///
    /// # Panics
    ///
    /// On any other op.
    pub(super) fn term(&self) -> &Term {
        match self {
            Op::Term(term) => term,
            op => panic!("not a term: {op:?}"),
        }
    }
}

impl BooleanExpr {
    /// Appends a leaf.
    pub(super) fn push_term(&mut self, term: Term) {
        self.ops.push(Op::Term(term));
    }

    /// Negates the subtree just appended.
    pub(super) fn push_not(&mut self) {
        self.ops.push(Op::Not);
    }

    /// Joins the `n` subtrees just appended with `AND`. One subtree is
    /// left as it is.
    pub(super) fn close_and(&mut self, n: u32) {
        if n != 1 {
            self.ops.push(Op::And(n));
        }
    }

    /// Joins the `n` subtrees just appended with `OR`. One subtree is left
    /// as it is.
    pub(super) fn close_or(&mut self, n: u32) {
        if n != 1 {
            self.ops.push(Op::Or(n));
        }
    }

    /// Takes the finished expression, leaving `self` empty, and indexes its
    /// attributes.
    pub(super) fn finish(&mut self) -> BooleanExpr {
        let mut expr = std::mem::take(self);
        let ops = &expr.ops;
        let key = |i: &u32| ops[*i as usize].term().key.as_str();
        let mut attributes: Vec<u32> = (0..ops.len())
            .filter(|&i| matches!(ops[i], Op::Term(_)))
            .map(|i| u32::try_from(i).expect("under 2^32 ops"))
            .collect();
        attributes.sort_unstable_by(|a, b| key(a).cmp(key(b)));
        attributes.dedup_by(|a, b| key(a) == key(b));
        expr.attributes = attributes;
        expr
    }

    pub(super) fn into_ops(self) -> Vec<Op> {
        self.ops
    }

    #[cfg(test)]
    pub(super) fn ops(&self) -> &[Op] {
        &self.ops
    }

    /// Every attribute the expression names, as written, sorted, each once.
    /// Includes attributes that normalization may later drop, such as both
    /// sides of `a=1 OR NOT a=1`.
    pub fn attributes(&self) -> impl Iterator<Item = &str> {
        self.attributes
            .iter()
            .map(|&i| self.ops[i as usize].term().key.as_str())
    }
}

/// An expression as a nested tree, for tests to write expected values and
/// generate expressions. [`From`] flattens it as the grammar would.
#[cfg(test)]
#[derive(Debug, Clone)]
pub(super) enum Tree {
    Term(Term),
    Not(Box<Tree>),
    And(Vec<Tree>),
    Or(Vec<Tree>),
}

#[cfg(test)]
impl From<Term> for Tree {
    fn from(t: Term) -> Self {
        Tree::Term(t)
    }
}

#[cfg(test)]
impl From<Tree> for BooleanExpr {
    fn from(tree: Tree) -> Self {
        fn push(expr: &mut BooleanExpr, tree: Tree) {
            match tree {
                Tree::Term(t) => expr.push_term(t),
                Tree::Not(t) => {
                    push(expr, *t);
                    expr.push_not();
                }
                // Unlike `close_*`, keeps a one-operand node, so a test can
                // build any shape.
                Tree::And(ts) => {
                    let n = ts.len() as u32;
                    ts.into_iter().for_each(|t| push(expr, t));
                    expr.ops.push(Op::And(n));
                }
                Tree::Or(ts) => {
                    let n = ts.len() as u32;
                    ts.into_iter().for_each(|t| push(expr, t));
                    expr.ops.push(Op::Or(n));
                }
            }
        }
        let mut expr = BooleanExpr::default();
        push(&mut expr, tree);
        expr.finish()
    }
}

/// Lets a test compare a parse with the tree it expects.
#[cfg(test)]
impl PartialEq<Tree> for BooleanExpr {
    // Test-only, so building the expected value to compare with is fine.
    #[allow(clippy::cmp_owned)]
    fn eq(&self, tree: &Tree) -> bool {
        *self == BooleanExpr::from(tree.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::core::assignment::Value;

    fn term(key: &str) -> Tree {
        Term::is_in(key, vec![Value::Integer(1)]).into()
    }

    #[test]
    fn flattens_in_post_order() {
        let leaf = |key| Op::Term(Term::is_in(key, vec![Value::Integer(1)]));
        let expr = BooleanExpr::from(Tree::Or(vec![
            Tree::Not(Box::new(Tree::And(vec![term("a"), term("b")]))),
            term("c"),
        ]));
        assert_eq!(
            expr.ops(),
            [
                leaf("a"),
                leaf("b"),
                Op::And(2),
                Op::Not,
                leaf("c"),
                Op::Or(2)
            ]
        );
    }

    #[test]
    fn attributes_are_sorted_and_unique() {
        let expr = BooleanExpr::from(Tree::Or(vec![
            Tree::Not(Box::new(Tree::And(vec![term("state"), term("age")]))),
            term("age"),
        ]));
        assert_eq!(expr.attributes().collect::<Vec<_>>(), ["age", "state"]);
    }
}

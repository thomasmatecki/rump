//! The expression tree, shared by the grammar and normalization.

use std::collections::BTreeMap;

use crate::core::assignment::AttributeType;
use crate::core::expr::error::ExprError;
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
///
/// # Subtrees are slices
///
/// Every subtree is a contiguous run of `ops` ending at its root, and since
/// the terms are in place, that slice is a complete expression on its own:
///
/// ```text
/// index:  0        1        2       3    4        5
/// op:     Term(a)  Term(b)  And(2)  Not  Term(c)  Or(2)
///
/// a AND b        = ops[0..3]
/// NOT (a AND b)  = ops[0..4]
/// c              = ops[4..5]
/// ```
///
/// A subtree's end is its root, but its start isn't stored. Finding it means
/// walking back from the root, counting the subtrees still owed: a `Term`
/// owes none, a `Not` one, an `And(n)` or `Or(n)` n. That walk is what
/// normalization's `Expander` does. To slice subtrees directly, store each
/// operator's subtree length in it (`Not(len)`, `And(n, len)`,
/// `Or(n, len)`): the grammar knows it when it appends the operator, as the
/// ops appended since the subtree began, and an op is already the size of a
/// `Term`, so the field is likely free. Then a subtree is
/// `ops[root + 1 - len..=root]`. An operator's operands still aren't
/// delimited from one another without the walk or those lengths.
#[derive(Debug, Default, PartialEq, Eq, Clone)]
pub struct BooleanExpr {
    ops: Vec<Op>,
    attributes: Attributes,
}

/// The attributes an expression names, each with the type of the values it
/// is compared with.
pub type Attributes = BTreeMap<String, AttributeType>;

/// The type each attribute in `ops` is compared with, or the first
/// attribute that has none or two.
fn attribute_types(ops: &[Op]) -> Result<Attributes, ExprError> {
    let mut types: BTreeMap<&str, Option<AttributeType>> = BTreeMap::new();
    for op in ops {
        let Op::Term(term) = op else { continue };
        let ty = types.entry(term.key.as_str()).or_default();
        for value in &term.values {
            let value_type = value.attribute_type();
            match *ty {
                None => *ty = Some(value_type),
                Some(t) if t == value_type => {}
                Some(_) => {
                    return Err(ExprError::MixedTypes(term.key.clone()));
                }
            }
        }
    }
    types
        .into_iter()
        .map(|(key, ty)| {
            let ty = ty.ok_or_else(|| ExprError::NoValues(key.to_string()))?;
            Ok((key.to_string(), ty))
        })
        .collect()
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

    /// Takes the finished expression, leaving `self` empty, and types its
    /// attributes. Fails if an attribute is compared with no values, or
    /// with values of both types.
    pub(super) fn finish(&mut self) -> Result<BooleanExpr, ExprError> {
        let mut expr = std::mem::take(self);
        expr.attributes = attribute_types(&expr.ops)?;
        Ok(expr)
    }

    pub(super) fn into_ops(self) -> Vec<Op> {
        self.ops
    }

    #[cfg(test)]
    pub(super) fn ops(&self) -> &[Op] {
        &self.ops
    }

    /// Every attribute the expression names, as written, with its type.
    /// Includes attributes that normalization may later drop, such as both
    /// sides of `a=1 OR NOT a=1`.
    pub fn attributes(&self) -> &Attributes {
        &self.attributes
    }
}

/// An expression as a nested tree, for tests to write expected values and
/// generate expressions. [`From`] flattens it as the grammar would, but
/// leaves the attributes empty, so a test can build expressions the parser
/// rejects, such as `a IN {}`: normalization doesn't read them.
/// [`BooleanExpr::finish`] types them.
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
        expr
    }
}

/// Lets a test compare a parse with the tree it expects: their ops, since
/// `From<Tree>` leaves the attributes untyped.
#[cfg(test)]
impl PartialEq<Tree> for BooleanExpr {
    fn eq(&self, tree: &Tree) -> bool {
        self.ops == BooleanExpr::from(tree.clone()).ops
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

    fn finished(tree: Tree) -> Result<BooleanExpr, ExprError> {
        BooleanExpr::from(tree).finish()
    }

    #[test]
    fn attributes_are_typed_once_each() {
        let expr = finished(Tree::Or(vec![
            Tree::Not(Box::new(Tree::And(vec![term("state"), term("age")]))),
            term("age"),
        ]));
        assert_eq!(
            expr.unwrap().attributes(),
            &Attributes::from([
                ("age".to_string(), AttributeType::Integer),
                ("state".to_string(), AttributeType::Integer),
            ])
        );
    }

    fn leaf(key: &str, values: Vec<Value>) -> Tree {
        Tree::Term(Term::is_in(key, values))
    }

    #[test]
    fn an_empty_set_types_nothing() {
        let expr = finished(Tree::Or(vec![
            leaf("a", vec![Value::Integer(1)]),
            leaf("a", vec![]),
        ]));
        assert_eq!(
            expr.unwrap().attributes(),
            &Attributes::from([("a".to_string(), AttributeType::Integer)])
        );
    }

    #[test]
    fn an_attribute_without_values_is_an_error() {
        let expr = finished(Tree::And(vec![term("a"), leaf("b", vec![])]));
        assert_eq!(expr, Err(ExprError::NoValues("b".to_string())));
    }

    #[test]
    fn an_attribute_of_both_types_is_an_error() {
        let string = || Value::String("x".to_string());
        let across =
            finished(Tree::Or(vec![term("a"), leaf("a", vec![string()])]));
        assert_eq!(across, Err(ExprError::MixedTypes("a".to_string())));
        let within = finished(leaf("a", vec![Value::Integer(1), string()]));
        assert_eq!(within, Err(ExprError::MixedTypes("a".to_string())));
    }
}

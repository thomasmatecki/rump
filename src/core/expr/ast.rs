//! The expression tree, shared by the grammar and normalization.

use std::collections::BTreeMap;

use crate::core::expr::error::ExprError;
use crate::core::schema::{Attribute, Type};
use crate::core::term::{Term, TermRef};
use crate::core::value::Value;

/// An expression as parsed: its tree, and what the tree is known to contain.
/// The tree is private to [`expr`](crate::core::expr): outside it, an
/// expression is only parsed, read for its metadata, and normalized.
///
/// The tree is flat, one vector however many operators it has. `ops` holds it
/// in post-order, each operator after its operands, with the terms in place.
/// `NOT (a AND b) OR c` is
///
/// ```text [Term(a), Term(b), And(2), Not, Term(c), Or(2)] ```
///
/// Read from the end, that is the tree top-down: the root, then each operand's
/// subtree, right to left.
///
/// # Subtrees are slices
///
/// Every subtree is a contiguous run of `ops` ending at its root, and since the
/// terms are in place, that slice is a complete expression on its own:
///
/// ```text index:  0        1        2       3    4        5 op:     Term(a)
/// Term(b)  And(2)  Not  Term(c)  Or(2)
///
/// a AND b        = ops[0..3] NOT (a AND b)  = ops[0..4] c              =
/// ops[4..5] ```
///
/// A subtree's end is its root, but its start isn't stored. Finding it means
/// walking back from the root, counting the subtrees still owed: a `Term` owes
/// none, a `Not` one, an `And(n)` or `Or(n)` n. That walk is what
/// normalization's `Expander` does. To slice subtrees directly, store each
/// operator's subtree length in it (`Not(len)`, `And(n, len)`, `Or(n, len)`):
/// the grammar knows it when it appends the operator, as the ops appended since
/// the subtree began, and an op is already the size of a `Term`, so the field
/// is likely free. Then a subtree is `ops[root + 1 - len..=root]`. An
/// operator's operands still aren't delimited from one another without the walk
/// or those lengths.
#[derive(Debug, Default, PartialEq, Eq, Clone)]
pub struct BooleanExpr {
    ops: Vec<Op>,
    /// Indexed by [`AttributeId`]: each term names its attribute by id, so
    /// the name is stored once however many terms use it.
    attributes: Vec<Attribute>,
}

/// An attribute of one [`BooleanExpr`]: its index in the expression's
/// attributes, in the order the parser first saw them. Means nothing
/// outside that expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct AttributeId(u32);

/// A term inside a [`BooleanExpr`]: a [`Term`] whose key is an
/// [`AttributeId`] into the expression's attributes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ExprTerm {
    pub(super) attribute: AttributeId,
    pub(super) negated: bool,
    pub(super) values: Vec<Value>,
}

impl ExprTerm {
    /// The term with its attribute's name, from the expression's
    /// `attributes`.
    pub(super) fn resolve<'a>(
        &'a self,
        attributes: &'a [Attribute],
    ) -> TermRef<'a> {
        TermRef {
            key: &attributes[self.attribute.0 as usize].name,
            negated: self.negated,
            values: &self.values,
        }
    }
}

/// A clause as the grammar reads it, its field borrowed from the input.
/// The expression parser turns it into a term naming its attribute by id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clause<'i> {
    pub key: &'i str,
    pub negated: bool,
    pub values: Vec<Value>,
}

impl From<Clause<'_>> for Term {
    fn from(c: Clause<'_>) -> Self {
        Term::new(c.key, c.negated, c.values)
    }
}

/// A [`BooleanExpr`] being parsed: the grammar appends to it as rules
/// reduce, and `ExprParser::parse_str` then `finish`es it.
///
/// Parse-only state lives here, not in `BooleanExpr`, which the command
/// parser moves by value on every shift and reduce: 24 more bytes there
/// cost `engine/insert` about 20%.
#[derive(Debug, Default)]
pub(super) struct ExprBuilder<'i> {
    ops: Vec<Op>,
    /// Each attribute's id, by name.
    ids: BTreeMap<&'i str, AttributeId>,
    /// Indexed by id: each attribute's name, and its type once a term
    /// compares it with values. `a IN {}` alone leaves it untyped, which
    /// `finish` rejects.
    attributes: Vec<(&'i str, Option<Type>)>,
}

/// One node of a [`BooleanExpr`], in post-order. An operator's operands are
/// the subtrees just before it. The grammar extends a chain like
/// `a OR b OR c` into one n-ary `Or(3)`.
#[derive(Debug, PartialEq, Eq, Clone)]
pub(super) enum Op {
    Term(ExprTerm),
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
    pub(super) fn term(&self) -> &ExprTerm {
        match self {
            Op::Term(term) => term,
            op => panic!("not a term: {op:?}"),
        }
    }
}

impl<'i> ExprBuilder<'i> {
    /// Appends a leaf and types its attribute. Fails if the attribute is
    /// compared with values of both types, in this term or across terms.
    pub(super) fn push_term(
        &mut self,
        clause: Clause<'i>,
    ) -> Result<(), ExprError> {
        let mixed = || ExprError::MixedTypes(clause.key.to_string());
        let ty = clause.values.first().map(Value::ty);
        if clause.values.iter().any(|v| Some(v.ty()) != ty) {
            return Err(mixed());
        }
        let attribute = self.intern(clause.key);
        let known = &mut self.attributes[attribute.0 as usize].1;
        match (*known, ty) {
            (Some(known), Some(ty)) if known != ty => return Err(mixed()),
            (None, Some(_)) => *known = ty,
            _ => {}
        }
        self.ops.push(Op::Term(ExprTerm {
            attribute,
            negated: clause.negated,
            values: clause.values,
        }));
        Ok(())
    }

    /// `key`'s id, new if this is its first term.
    fn intern(&mut self, key: &'i str) -> AttributeId {
        *self.ids.entry(key).or_insert_with(|| {
            self.attributes.push((key, None));
            AttributeId(self.attributes.len() as u32 - 1)
        })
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

    /// The finished expression, owning its attribute names. Fails if an
    /// attribute is compared with no values anywhere in it.
    pub(super) fn finish(self) -> Result<BooleanExpr, ExprError> {
        let attributes = self
            .attributes
            .into_iter()
            .map(|(name, ty)| match ty {
                Some(ty) => Ok(Attribute {
                    name: name.to_string(),
                    ty,
                }),
                None => Err(ExprError::NoValues(name.to_string())),
            })
            .collect::<Result<_, _>>()?;
        Ok(BooleanExpr {
            ops: self.ops,
            attributes,
        })
    }
}

impl BooleanExpr {
    /// Its ops, and the attributes their terms' ids index.
    pub(super) fn into_parts(self) -> (Vec<Op>, Vec<Attribute>) {
        (self.ops, self.attributes)
    }

    #[cfg(test)]
    pub(super) fn ops(&self) -> &[Op] {
        &self.ops
    }

    /// Every attribute the expression names, with its type, in the order
    /// first written. Includes attributes that normalization may later
    /// drop, such as both sides of `a=1 OR NOT a=1`.
    pub fn attributes(&self) -> &[Attribute] {
        &self.attributes
    }
}

/// An expression as a nested tree, for tests to write expected values and
/// generate expressions. [`From`] flattens it as the grammar would, but
/// leaves the attributes empty, so a test can build expressions the parser
/// rejects, such as `a IN {}`: normalization doesn't read them.
/// [`ExprBuilder`] types them.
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
        let mut builder = ExprBuilder::default();
        flatten(&mut builder, &tree, &ExprBuilder::push_untyped).unwrap();
        builder.finish_untyped()
    }
}

#[cfg(test)]
impl<'i> ExprBuilder<'i> {
    /// Like `push_term`, but never fails: an attribute keeps the first type
    /// it is compared with.
    fn push_untyped(&mut self, clause: Clause<'i>) -> Result<(), ExprError> {
        let attribute = self.intern(clause.key);
        let known = &mut self.attributes[attribute.0 as usize].1;
        if known.is_none() {
            *known = clause.values.first().map(Value::ty);
        }
        self.ops.push(Op::Term(ExprTerm {
            attribute,
            negated: clause.negated,
            values: clause.values,
        }));
        Ok(())
    }

    /// Like `finish`, but never fails: an attribute with no values is
    /// typed `Integer`, which normalization doesn't read.
    fn finish_untyped(self) -> BooleanExpr {
        let attributes = self
            .attributes
            .into_iter()
            .map(|(name, ty)| Attribute {
                name: name.to_string(),
                ty: ty.unwrap_or(Type::Integer),
            })
            .collect();
        BooleanExpr {
            ops: self.ops,
            attributes,
        }
    }
}

/// Flattens `tree` as the grammar would, typing its attributes, and
/// finishes it.
#[cfg(test)]
pub(super) fn typed(tree: Tree) -> Result<BooleanExpr, ExprError> {
    let mut builder = ExprBuilder::default();
    flatten(&mut builder, &tree, &ExprBuilder::push_term)?;
    builder.finish()
}

/// Appends `tree` to `builder` in post-order, each term through
/// `push_term`.
#[cfg(test)]
fn flatten<'t>(
    builder: &mut ExprBuilder<'t>,
    tree: &'t Tree,
    push_term: &impl Fn(&mut ExprBuilder<'t>, Clause<'t>) -> Result<(), ExprError>,
) -> Result<(), ExprError> {
    match tree {
        Tree::Term(t) => push_term(
            builder,
            Clause {
                key: &t.key,
                negated: t.negated,
                values: t.values.clone(),
            },
        )?,
        Tree::Not(t) => {
            flatten(builder, t, push_term)?;
            builder.push_not();
        }
        // Unlike `close_*`, keeps a one-operand node, so a test can build
        // any shape.
        Tree::And(ts) => {
            for t in ts {
                flatten(builder, t, push_term)?;
            }
            builder.ops.push(Op::And(ts.len() as u32));
        }
        Tree::Or(ts) => {
            for t in ts {
                flatten(builder, t, push_term)?;
            }
            builder.ops.push(Op::Or(ts.len() as u32));
        }
    }
    Ok(())
}

/// An expression's attributes as `(name, type)` pairs, in name order. A
/// test compares these rather than the attributes, whose equality ignores
/// types.
#[cfg(test)]
pub(super) fn types(expr: &BooleanExpr) -> Vec<(&str, Type)> {
    let mut types: Vec<_> = expr
        .attributes
        .iter()
        .map(|a| (a.name.as_str(), a.ty))
        .collect();
    types.sort_unstable_by_key(|&(name, _)| name);
    types
}

/// Lets a test compare a parse with the tree it expects: their ops and
/// attribute names, since `From<Tree>` doesn't check types.
#[cfg(test)]
impl PartialEq<Tree> for BooleanExpr {
    fn eq(&self, tree: &Tree) -> bool {
        let names = |e: &BooleanExpr| {
            e.attributes
                .iter()
                .map(|a| a.name.clone())
                .collect::<Vec<_>>()
        };
        let other = BooleanExpr::from(tree.clone());
        self.ops == other.ops && names(self) == names(&other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn term(key: &str) -> Tree {
        Term::is_in(key, vec![Value::Integer(1)]).into()
    }

    #[test]
    fn flattens_in_post_order() {
        let leaf = |id| {
            Op::Term(ExprTerm {
                attribute: AttributeId(id),
                negated: false,
                values: vec![Value::Integer(1)],
            })
        };
        let expr = BooleanExpr::from(Tree::Or(vec![
            Tree::Not(Box::new(Tree::And(vec![term("a"), term("b")]))),
            term("c"),
        ]));
        assert_eq!(
            expr.ops(),
            [leaf(0), leaf(1), Op::And(2), Op::Not, leaf(2), Op::Or(2)]
        );
        let names: Vec<_> =
            expr.attributes().iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["a", "b", "c"]);
    }

    fn finished(tree: Tree) -> Result<BooleanExpr, ExprError> {
        typed(tree)
    }

    #[test]
    fn attributes_are_typed_once_each() {
        let expr = finished(Tree::Or(vec![
            Tree::Not(Box::new(Tree::And(vec![term("state"), term("age")]))),
            term("age"),
        ]));
        assert_eq!(
            types(&expr.unwrap()),
            [("age", Type::Integer), ("state", Type::Integer)]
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
        assert_eq!(types(&expr.unwrap()), [("a", Type::Integer)]);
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

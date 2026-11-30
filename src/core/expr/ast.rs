//! The expression tree, shared by the grammar and normalization.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;

use crate::core::decimal::ScaleError;
use crate::core::expr::error::ExprError;
use crate::core::expr::normalize::MAX_DEPTH;
use crate::core::request::FieldRef;
use crate::core::schema::{FieldId, Schema, Type, TypeMismatch};
use crate::core::term::{Term, Unscalable};
use crate::core::value::Value;

/// An expression as parsed. Outside [`expr`](crate::core::expr), an
/// expression is parsed or built with an [`ExprBuilder`], read (its
/// [`ops`](Self::ops), or just its terms), and normalized.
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
///
/// Keys are field names as parsed; a space maps them to ids with
/// [`map_keys`](Self::map_keys) before an engine sees them.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct BooleanExpr<K> {
    ops: Vec<Op<K>>,
}

// By hand: deriving would require `K: Default`.
impl<K> Default for BooleanExpr<K> {
    fn default() -> Self {
        Self { ops: Vec::new() }
    }
}

/// Builds a [`BooleanExpr`] from its ops in post-order, checking its shape
/// as it goes: every operator has its operands, exactly one expression is
/// left at the end, and it nests no deeper than [`MAX_DEPTH`]. For
/// expressions that don't come from the grammar, such as a decoded
/// [`wire::Expr`](crate::core::wire::Expr); the grammar's always have the
/// right shape.
///
/// `NOT (a AND b) OR c`:
///
/// ```text
/// term(a), term(b), and(2), not(), term(c), or(2), finish()
/// ```
#[derive(Debug)]
pub struct ExprBuilder<K = String> {
    expr: BooleanExpr<K>,
    /// How deep each subtree appended and not yet joined nests, oldest
    /// first. One entry when the expression is complete.
    depths: Vec<usize>,
    /// How many ops have been appended, for errors to say which one.
    received: usize,
}

impl<K> ExprBuilder<K> {
    pub fn new() -> Self {
        Self {
            expr: BooleanExpr::default(),
            depths: Vec::new(),
            received: 0,
        }
    }

    /// Appends a leaf.
    pub fn term(&mut self, term: Term<K>) {
        self.received += 1;
        self.expr.push_term(term);
        self.depths.push(1);
    }

    /// Negates the subtree just appended.
    pub fn not(&mut self) -> Result<(), ExprError> {
        let at = self.received;
        self.received += 1;
        let depth = self
            .depths
            .last_mut()
            .ok_or(ExprError::MissingOperands { at })?;
        *depth += 1;
        if *depth > MAX_DEPTH {
            return Err(ExprError::TooDeep { limit: MAX_DEPTH });
        }
        self.expr.push_not();
        Ok(())
    }

    /// Joins the `n` subtrees just appended with `AND`.
    pub fn and(&mut self, n: u32) -> Result<(), ExprError> {
        self.join(n)?;
        self.expr.close_and(n);
        Ok(())
    }

    /// Joins the `n` subtrees just appended with `OR`.
    pub fn or(&mut self, n: u32) -> Result<(), ExprError> {
        self.join(n)?;
        self.expr.close_or(n);
        Ok(())
    }

    /// The expression, if the ops made exactly one.
    pub fn finish(self) -> Result<BooleanExpr<K>, ExprError> {
        match self.depths.len() {
            1 => Ok(self.expr),
            subtrees => Err(ExprError::NotOneExpression { subtrees }),
        }
    }

    /// Replaces the last `n` subtrees' depths with the joined subtree's.
    /// Joining one subtree adds no operator, so no level.
    fn join(&mut self, n: u32) -> Result<(), ExprError> {
        let at = self.received;
        self.received += 1;
        let n = n as usize;
        if n == 0 {
            return Err(ExprError::NoOperands { at });
        }
        let Some(first) = self.depths.len().checked_sub(n) else {
            return Err(ExprError::MissingOperands { at });
        };
        let deepest = self.depths.drain(first..).max().unwrap_or(0);
        let depth = if n == 1 { deepest } else { deepest + 1 };
        if depth > MAX_DEPTH {
            return Err(ExprError::TooDeep { limit: MAX_DEPTH });
        }
        self.depths.push(depth);
        Ok(())
    }
}

impl<K> Default for ExprBuilder<K> {
    fn default() -> Self {
        Self::new()
    }
}

/// A [`BooleanExpr`]'s size, for logs: see [`BooleanExpr::shape`]. `depth`
/// counts a term as 1 and each operator above it as one more.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Shape {
    pub terms: u32,
    pub ands: u32,
    pub ors: u32,
    pub nots: u32,
    pub depth: u32,
}

/// `15 terms, 7 ands, 3 ors, 0 nots, depth 5`.
impl fmt::Display for Shape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Shape {
            terms,
            ands,
            ors,
            nots,
            depth,
        } = self;
        write!(
            f,
            "{terms} terms, {ands} ands, {ors} ors, {nots} nots, depth {depth}"
        )
    }
}

/// One node of a [`BooleanExpr`], in post-order. An operator's operands are
/// the subtrees just before it. The grammar extends a chain like
/// `a OR b OR c` into one n-ary `Or(3)`.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Op<K = String> {
    Term(Term<K>),
    /// Negates the subtree before it.
    Not,
    /// The conjunction of the subtrees before it.
    And(u32),
    /// The disjunction of the subtrees before it.
    Or(u32),
}

impl<K: fmt::Debug> Op<K> {
    /// The term of an `Op::Term`.
    ///
    /// # Panics
    ///
    /// On any other op.
    pub(super) fn term(&self) -> &Term<K> {
        match self {
            Op::Term(term) => term,
            op => panic!("not a term: {op:?}"),
        }
    }
}

impl<K> BooleanExpr<K> {
    /// Appends a leaf.
    pub(super) fn push_term(&mut self, term: Term<K>) {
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

    /// Takes the finished expression, leaving `self` empty for the next.
    pub(super) fn finish(&mut self) -> BooleanExpr<K> {
        std::mem::take(self)
    }

    pub(super) fn into_ops(self) -> Vec<Op<K>> {
        self.ops
    }

    /// The ops, in post-order.
    pub fn ops(&self) -> &[Op<K>] {
        &self.ops
    }

    /// How many of each op the expression has, and how deeply they nest,
    /// for logs. One pass over the ops, with a stack as deep as the tree.
    pub fn shape(&self) -> Shape {
        let mut shape = Shape::default();
        // The depth of each subtree not yet joined into its parent.
        let mut depths: Vec<u32> = Vec::new();
        for op in &self.ops {
            let (n, depth) = match op {
                Op::Term(_) => {
                    shape.terms += 1;
                    (0, 1)
                }
                Op::Not => {
                    shape.nots += 1;
                    (1, 0)
                }
                Op::And(n) => {
                    shape.ands += 1;
                    (*n as usize, 0)
                }
                Op::Or(n) => {
                    shape.ors += 1;
                    (*n as usize, 0)
                }
            };
            let below = depths.len().saturating_sub(n);
            let children = depths.drain(below..).max().unwrap_or(0);
            depths.push(depth.max(children + 1));
        }
        shape.depth = depths.into_iter().max().unwrap_or(0);
        shape
    }

    /// Every term, in the order written.
    pub fn terms(&self) -> impl Iterator<Item = &Term<K>> {
        self.ops.iter().filter_map(|op| match op {
            Op::Term(term) => Some(term),
            _ => None,
        })
    }

    /// The same expression with each term's key replaced by `f` of it, e.g.
    /// field names by their ids.
    pub fn map_keys<J>(self, mut f: impl FnMut(K) -> J) -> BooleanExpr<J> {
        let ops = self.ops.into_iter().map(|op| match op {
            Op::Term(Term {
                key,
                negated,
                values,
                ranges,
            }) => Op::Term(Term {
                key: f(key),
                negated,
                values,
                ranges,
            }),
            Op::Not => Op::Not,
            Op::And(n) => Op::And(n),
            Op::Or(n) => Op::Or(n),
        });
        BooleanExpr { ops: ops.collect() }
    }
}

/// Why [`BooleanExpr::bind`] failed: the decimal field `field`, of scale
/// `scale`, can't hold `value`, for the reason `error` gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindError {
    pub field: String,
    pub scale: u8,
    pub value: Value,
    pub error: ScaleError,
}

impl BooleanExpr<FieldRef<String>> {
    /// The type of each field the terms by name compare with values,
    /// borrowed from the terms. A field compared only with `{}` gets no
    /// type and isn't included, nor is a term by id, which the space checks
    /// against the type its schema gives the id. Fails on the first value
    /// whose type differs from an earlier value's for the same field, in
    /// one term or across terms.
    pub fn fields(&self) -> Result<BTreeMap<&str, Type>, TypeMismatch> {
        let mut fields = BTreeMap::new();
        for term in self.terms() {
            let FieldRef::Name(name) = &term.key else {
                continue;
            };
            let mismatch = |expected, actual| TypeMismatch {
                field: name.clone(),
                expected,
                actual,
            };
            let ty = term.ty().map_err(|d| mismatch(d.first, d.other))?;
            let Some(ty) = ty else { continue };
            match fields.entry(name.as_str()) {
                Entry::Vacant(e) => {
                    e.insert(ty);
                }
                // An integer term and a decimal one make a decimal field.
                Entry::Occupied(mut e) => match e.get().join(ty) {
                    Some(joined) => *e.get_mut() = joined,
                    None => return Err(mismatch(*e.get(), ty)),
                },
            }
        }
        Ok(fields)
    }

    /// The same expression keyed by id and bound to its fields' types: each
    /// field name replaced by its id in `schema`, which has every name that
    /// a value types, each id kept, and each term [bound](Term::bind) to its
    /// field's type, so a decimal field's terms hold units of its scale. A
    /// name compared only with `{}` has none and gets [`FieldId::UNTYPED`].
    ///
    /// Fails on a value that a decimal field can't hold: too large, or with
    /// a nonzero digit past its scale.
    pub fn bind(
        self,
        schema: &Schema,
    ) -> Result<BooleanExpr<FieldId>, Box<BindError>> {
        let ops = self
            .ops
            .into_iter()
            .map(|op| match op {
                Op::Term(term) => {
                    let (id, ty) = match &term.key {
                        FieldRef::Name(name) => schema
                            .by_name(name)
                            .map_or((FieldId::UNTYPED, None), |(id, ty)| {
                                (id, Some(ty))
                            }),
                        FieldRef::Id(id) => {
                            (*id, schema.by_id(*id).map(|(_, ty)| ty))
                        }
                    };
                    let term = Term {
                        key: id,
                        negated: term.negated,
                        values: term.values,
                        ranges: term.ranges,
                    };
                    let Some(ty) = ty else {
                        return Ok(Op::Term(term));
                    };
                    // The field has a type, so the schema names it.
                    // Boxed, so each term's `Result` stays the size of
                    // an `Op`: they're collected for every `INSERT`.
                    let error = |Unscalable { value, error }| {
                        Box::new(BindError {
                            field: schema.by_id(id).map_or_else(
                                || id.to_string(),
                                |(name, _)| name.to_string(),
                            ),
                            scale: ty.scale().unwrap_or(0),
                            value,
                            error,
                        })
                    };
                    term.bind(ty).map(Op::Term).map_err(error)
                }
                Op::Not => Ok(Op::Not),
                Op::And(n) => Ok(Op::And(n)),
                Op::Or(n) => Ok(Op::Or(n)),
            })
            .collect::<Result<_, _>>()?;
        Ok(BooleanExpr { ops })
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
impl From<Tree> for BooleanExpr<String> {
    fn from(tree: Tree) -> Self {
        fn push(expr: &mut BooleanExpr<String>, tree: Tree) {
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

/// Lets a test compare a parse with the tree it expects.
#[cfg(test)]
impl PartialEq<Tree> for BooleanExpr<String> {
    fn eq(&self, tree: &Tree) -> bool {
        self.ops == BooleanExpr::from(tree.clone()).ops
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `NOT (a AND b) OR c`: three terms under an `OR`, the `AND` two
    /// levels down and its terms a third.
    #[test]
    fn shape_counts_ops_and_depth() {
        let expr = BooleanExpr::from(Tree::Or(vec![
            Tree::Not(Box::new(Tree::And(vec![term("a"), term("b")]))),
            term("c"),
        ]));
        assert_eq!(
            expr.shape(),
            Shape {
                terms: 3,
                ands: 1,
                ors: 1,
                nots: 1,
                depth: 4,
            }
        );
        assert_eq!(
            expr.shape().to_string(),
            "3 terms, 1 ands, 1 ors, 1 nots, depth 4"
        );
        assert_eq!(BooleanExpr::from(term("a")).shape().depth, 1);
    }

    use crate::core::value::Value;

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

    fn leaf(key: &str, values: Vec<Value>) -> Tree {
        Tree::Term(Term::is_in(key, values))
    }

    /// `tree`, every field by name.
    fn named(tree: Tree) -> BooleanExpr<FieldRef<String>> {
        BooleanExpr::from(tree).map_keys(FieldRef::Name)
    }

    #[test]
    fn fields_are_typed_once_each_by_name() {
        let expr = named(Tree::Or(vec![
            Tree::Not(Box::new(Tree::And(vec![
                leaf("state", vec![Value::from("NY")]),
                term("age"),
            ]))),
            term("age"),
            leaf("tag", vec![]),
        ]));
        assert_eq!(
            expr.fields(),
            Ok(BTreeMap::from([
                ("age", Type::Integer),
                ("state", Type::String),
            ]))
        );
    }

    #[test]
    fn an_field_of_two_types_is_an_error() {
        let mismatch = |expected, actual| {
            Err(TypeMismatch {
                field: "a".to_string(),
                expected,
                actual,
            })
        };
        let across =
            Tree::Or(vec![term("a"), leaf("a", vec![Value::from("x")])]);
        assert_eq!(
            named(across).fields(),
            mismatch(Type::Integer, Type::String)
        );
        let within = leaf("a", vec![Value::from("x"), Value::Integer(1)]);
        assert_eq!(
            named(within).fields(),
            mismatch(Type::String, Type::Integer)
        );
    }

    /// Terms by id are left to the space, which knows their types.
    #[test]
    fn fields_leave_out_terms_by_id() {
        let expr =
            named(Tree::And(vec![term("age"), term("zone")])).map_keys(|key| {
                match key {
                    FieldRef::Name(name) if name == "zone" => {
                        FieldRef::Id(FieldId::new(0))
                    }
                    key => key,
                }
            });
        assert_eq!(expr.fields(), Ok(BTreeMap::from([("age", Type::Integer)])));
    }
}

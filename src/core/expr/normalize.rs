//! BooleanExpr → DNF, the shape the index ingests.

use crate::core::expr::ast::{BooleanExpr, Op};
use crate::core::expr::error::ExprError;
use crate::core::term::Conjunction;

/// DNF is exponential in the worst case (`AND` of n two-way `OR`s yields 2ⁿ
/// conjunctions), so one query could otherwise exhaust CPU and memory. The
/// cap applies to the raw expansion, before simplification shrinks it.
pub const MAX_CONJUNCTIONS: usize = 10_000;

/// An OR of conjunctions. Empty means `false`. A single empty conjunction
/// means `true`.
///
/// Each conjunction is simplified and canonical: terms are sorted, values are
/// sorted and deduplicated, there is at most one `∉` term per key, no `∈`
/// value is also excluded, and unsatisfiable conjunctions are dropped. Two
/// conjunctions are never identical.
#[derive(Debug)]
pub struct DisjunctiveNormalForm(Vec<Conjunction>);

impl DisjunctiveNormalForm {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// `true` means the expression is unsatisfiable, not vacuously true.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Conjunction> {
        self.0.iter()
    }
}

/// Yields the conjunctions for [`ConjunctionIndex::insert`](crate::core::index::ConjunctionIndex::insert).
impl IntoIterator for DisjunctiveNormalForm {
    type Item = Conjunction;
    type IntoIter = std::vec::IntoIter<Conjunction>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl TryFrom<BooleanExpr> for DisjunctiveNormalForm {
    type Error = ExprError;

    fn try_from(expr: BooleanExpr) -> Result<Self, ExprError> {
        let (mut ops, attributes) = expr.into_parts();
        let mut expander = Expander {
            next: ops.len(),
            ops: &mut ops,
        };
        let expansion = expander.expand(false)?;
        debug_assert_eq!(expander.next, 0, "one tree");
        let mut conjunctions: Vec<Conjunction> = expansion
            .into_iter()
            .filter_map(|ids| {
                Conjunction::simplify(
                    ids.iter()
                        .map(|&i| ops[i as usize].term().resolve(&attributes)),
                )
            })
            .collect();
        // Sorting brings duplicates together without copying any.
        conjunctions.sort_unstable();
        conjunctions.dedup();
        Ok(DisjunctiveNormalForm(conjunctions))
    }
}

/// Raw DNF: an OR of ANDs of the indices of the expression's `Op::Term`s.
/// Indices, because expanding an `AND` copies each left conjunction once
/// per right one.
type Expansion = Vec<Vec<u32>>;

/// Walks a [`BooleanExpr`]'s post-order `ops` from the end, which visits
/// the tree top-down: each operator, then its operands' subtrees, right to
/// left.
struct Expander<'a> {
    /// Its terms are negated in place as `expand` reaches them.
    ops: &'a mut [Op],
    /// One past the next op to read.
    next: usize,
}

impl Expander<'_> {
    /// Expands the subtree ending at `next`, or its negation when `negate`
    /// is set, into DNF, and moves `next` before it. Negation is pushed
    /// down in the same pass (De Morgan swaps `And` and `Or`), so no
    /// intermediate negation-normal tree is built.
    fn expand(&mut self, negate: bool) -> Result<Expansion, ExprError> {
        self.next -= 1;
        let at = self.next;
        let (n, conjunction) = match &mut self.ops[at] {
            Op::Term(term) => {
                // Each leaf is reached once, since a subtree is expanded
                // once and its result copied, so it can be negated in
                // place.
                if negate {
                    term.negated = !term.negated;
                }
                return Ok(vec![vec![at as u32]]);
            }
            Op::Not => return self.expand(!negate),
            &mut Op::And(n) => (n, !negate),
            &mut Op::Or(n) => (n, negate),
        };
        if !conjunction {
            let mut out = Vec::new();
            for _ in 0..n {
                out.extend(self.expand(negate)?);
                check_limit(out.len())?;
            }
            return Ok(out);
        }
        // Starts from `true`, so an empty `And` stays vacuously true.
        let mut acc: Expansion = vec![vec![]];
        for _ in 0..n {
            let rhs = self.expand(negate)?;
            // The common case, e.g. one term in an `AND` chain: append in
            // place instead of rebuilding `acc`, which would be quadratic in
            // the chain length.
            if let [only] = rhs.as_slice() {
                acc.iter_mut().for_each(|l| l.extend_from_slice(only));
                continue;
            }
            check_limit(acc.len().saturating_mul(rhs.len()))?;
            acc = acc
                .iter()
                .flat_map(|l| {
                    rhs.iter().map(move |r| {
                        l.iter().chain(r.iter()).copied().collect()
                    })
                })
                .collect();
        }
        Ok(acc)
    }
}

fn check_limit(n: usize) -> Result<(), ExprError> {
    if n > MAX_CONJUNCTIONS {
        Err(ExprError::TooManyConjunctions {
            limit: MAX_CONJUNCTIONS,
        })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {

    use std::collections::HashMap;
    use std::vec;

    use lazy_static::lazy_static;
    use proptest::prelude::*;

    use super::*;
    use crate::core::expr::ast::Tree;
    use crate::core::term::{Term, TermRef};

    impl Term {
        /// Flips `∈`/`∉`, as normalization does to a leaf under an odd
        /// number of `NOT`s.
        fn negate(mut self) -> Self {
            self.negated = !self.negated;
            self
        }
    }
    use crate::core::value::Value;

    macro_rules! term {
    ($key:expr, In, $($val:expr),+ $(,)?) => {
        Term::is_in($key, vec![$($val.into()),+])
    };
    ($key:expr, NotIn, $($val:expr),+ $(,)?) => {
        Term::not_in($key, vec![$($val.into()),+])
    };
}

    macro_rules! and {
        ($($e:expr),+ $(,)?) => {
            Tree::And(vec![$($e.into()),+])
        };
    }

    macro_rules! or {
        ($($e:expr),+ $(,)?) => {
            Tree::Or(vec![$($e.into()),+])
        };
    }

    macro_rules! not {
        ($e:expr) => {
            Tree::Not(Box::new($e.into()))
        };
    }

    lazy_static! {
        static ref T0: Term = term!("age", In, 3);
        static ref T1: Term = term!("state", In, "NY");
        static ref T2: Term = term!("city", In, "NYC");
        static ref T3: Term = term!("country", In, "USA");
        static ref T4: Term = term!("gender", In, "F");
        static ref T5: Term = term!("income", In, 100000);
    }

    /// Order-insensitive view of a DNF: terms sorted within each conjunction,
    /// conjunctions sorted.
    fn dnf(tree: Tree) -> Vec<Vec<Term>> {
        let d =
            DisjunctiveNormalForm::try_from(BooleanExpr::from(tree)).unwrap();
        canonical(d.0.iter().map(|c| c.terms().to_vec()).collect())
    }

    fn canonical(mut conjunctions: Vec<Vec<Term>>) -> Vec<Vec<Term>> {
        conjunctions.iter_mut().for_each(|c| c.sort());
        conjunctions.sort();
        conjunctions
    }

    #[test]
    fn dnf_from_term() {
        assert_eq!(dnf(T0.clone().into()), canonical(vec![vec![T0.clone()]]));
    }

    #[test]
    fn dnf_from_not_in_term() {
        assert_eq!(
            dnf(not!(T0.clone())),
            canonical(vec![vec![T0.clone().negate()]])
        );
    }

    #[test]
    fn dnf_from_not_notin_term() {
        assert_eq!(
            dnf(not!(T0.clone().negate())),
            canonical(vec![vec![T0.clone()]])
        );
    }

    #[test]
    fn dnf_from_not_and() {
        assert_eq!(
            dnf(not!(and!(T0.clone(), T1.clone()))),
            canonical(vec![
                vec![T0.clone().negate()],
                vec![T1.clone().negate()]
            ])
        );
    }

    #[test]
    fn dnf_from_not_or() {
        assert_eq!(
            dnf(not!(or!(T0.clone(), T1.clone()))),
            canonical(vec![vec![T0.clone().negate(), T1.clone().negate()]])
        );
    }

    #[test]
    fn dnf_from_not_or_and() {
        assert_eq!(
            dnf(not!(or!(and!(T0.clone(), T1.clone())))),
            canonical(vec![
                vec![T0.clone().negate()],
                vec![T1.clone().negate()]
            ])
        );
    }

    #[test]
    fn dnf_from_not_and_or() {
        assert_eq!(
            dnf(not!(and!(or!(T0.clone(), T1.clone())))),
            canonical(vec![vec![T0.clone().negate(), T1.clone().negate()]])
        );
    }

    #[test]
    fn dnf_from_not_not_or() {
        assert_eq!(
            dnf(not!(not!(or!(T0.clone(), T1.clone())))),
            canonical(vec![vec![T0.clone()], vec![T1.clone()]])
        );
    }

    #[test]
    fn dnf_from_not_not_and() {
        assert_eq!(
            dnf(not!(not!(and!(T0.clone(), T1.clone())))),
            canonical(vec![vec![T0.clone(), T1.clone()]])
        );
    }

    #[test]
    fn dnf_from_nested_not_and_ors() {
        let expected = canonical(vec![
            vec![T0.clone().negate(), T1.clone().negate()],
            vec![T2.clone().negate(), T3.clone().negate()],
        ]);
        assert_eq!(
            dnf(not!(and!(
                or!(T0.clone(), T1.clone()),
                or!(T2.clone(), T3.clone())
            ))),
            expected
        );
        // De Morgan applied by hand gives the same result.
        assert_eq!(
            dnf(or!(
                not!(or!(T0.clone(), T1.clone())),
                not!(or!(T2.clone(), T3.clone()))
            )),
            expected
        );
    }

    #[test]
    fn dnf_from_nested_and_and_not_or() {
        assert_eq!(
            dnf(and!(
                and!(T0.clone(), T1.clone()),
                not!(or!(T2.clone(), T3.clone()))
            )),
            canonical(vec![vec![
                T0.clone(),
                T1.clone(),
                T2.clone().negate(),
                T3.clone().negate(),
            ]])
        );
    }

    #[test]
    fn dnf_from_and_of_ands() {
        // (A ∧ B) ∧ (C ∧ D) ∧ (E ∧ F) => A ∧ B ∧ C ∧ D ∧ E ∧ F
        assert_eq!(
            dnf(and!(
                and!(T0.clone(), T1.clone()),
                and!(T2.clone(), T3.clone()),
                and!(T4.clone(), T5.clone()),
            )),
            canonical(vec![vec![
                T0.clone(),
                T1.clone(),
                T2.clone(),
                T3.clone(),
                T4.clone(),
                T5.clone(),
            ]])
        );
    }

    #[test]
    fn dnf_from_nested_ands_of_ands() {
        // A ∧ B ∧ (C ∧ D ∧ (E ∧ F)) => A ∧ B ∧ C ∧ D ∧ E ∧ F
        assert_eq!(
            dnf(and!(and!(
                T0.clone(),
                T1.clone(),
                and!(T2.clone(), T3.clone(), and!(T4.clone(), T5.clone())),
            ))),
            canonical(vec![vec![
                T0.clone(),
                T1.clone(),
                T2.clone(),
                T3.clone(),
                T4.clone(),
                T5.clone(),
            ]])
        );
    }

    #[test]
    fn dnf_from_and_of_ors_and_ands() {
        // ((A ∧ B) ∨ C) ∧ (D ∨ E ∨ F)
        //   => (A ∧ B ∧ D) ∨ (A ∧ B ∧ E) ∨ (A ∧ B ∧ F)
        //    ∨ (C ∧ D) ∨ (C ∧ E) ∨ (C ∧ F)
        assert_eq!(
            dnf(and!(
                or!(and!(T0.clone(), T1.clone()), T2.clone()),
                or!(T3.clone(), T4.clone(), T5.clone()),
            )),
            canonical(vec![
                vec![T0.clone(), T1.clone(), T3.clone()],
                vec![T0.clone(), T1.clone(), T4.clone()],
                vec![T0.clone(), T1.clone(), T5.clone()],
                vec![T2.clone(), T3.clone()],
                vec![T2.clone(), T4.clone()],
                vec![T2.clone(), T5.clone()],
            ])
        );
    }

    #[test]
    fn dnf_from_empty_and_is_vacuously_true() {
        assert_eq!(dnf(Tree::And(vec![])), vec![vec![]]);
    }

    #[test]
    fn dnf_from_empty_or_is_vacuously_false() {
        assert_eq!(dnf(Tree::Or(vec![])), Vec::<Vec<Term>>::new());
    }

    #[test]
    fn dnf_over_the_limit_is_an_error() {
        // 2^14 > MAX_CONJUNCTIONS
        let expr = Tree::And(
            (0..14)
                .map(|i| {
                    let key = format!("k{i}");
                    or!(term!(&key, In, 1), term!(&key, In, 2))
                })
                .collect(),
        );
        assert_eq!(
            DisjunctiveNormalForm::try_from(BooleanExpr::from(expr))
                .unwrap_err(),
            ExprError::TooManyConjunctions {
                limit: MAX_CONJUNCTIONS
            }
        );
    }

    // ---- Simplification ---------------------------------------------------

    #[test]
    fn simplify_dedupes_values_within_a_term() {
        assert_eq!(
            dnf(term!("age", In, 3, 3).into()),
            vec![vec![term!("age", In, 3)]]
        );
    }

    #[test]
    fn simplify_merges_negations_on_one_key() {
        assert_eq!(
            dnf(and!(term!("age", NotIn, 3), term!("age", NotIn, 4, 3))),
            vec![vec![term!("age", NotIn, 3, 4)]]
        );
    }

    #[test]
    fn simplify_subtracts_excluded_values() {
        assert_eq!(
            dnf(and!(term!("age", In, 3, 4), term!("age", NotIn, 4))),
            canonical(vec![vec![term!("age", In, 3), term!("age", NotIn, 4)]])
        );
    }

    #[test]
    fn simplify_drops_unsatisfiable_conjunction() {
        assert_eq!(
            dnf(or!(
                and!(term!("c", NotIn, 2), term!("c", In, 2)),
                T0.clone()
            )),
            vec![vec![T0.clone()]]
        );
    }

    #[test]
    fn simplify_keeps_positive_terms_on_one_key_separate() {
        // Satisfiable by a multi-valued `tag = {a, b}`.
        assert_eq!(
            dnf(and!(term!("tag", In, "a"), term!("tag", In, "b"))),
            canonical(vec![vec![term!("tag", In, "a"), term!("tag", In, "b")]])
        );
    }

    #[test]
    fn simplify_drops_implied_positive_term() {
        assert_eq!(
            dnf(and!(term!("b", In, 2, 3), term!("b", In, 2))),
            vec![vec![term!("b", In, 2)]]
        );
    }

    #[test]
    fn simplify_dedupes_conjunctions() {
        assert_eq!(
            dnf(or!(
                and!(T0.clone(), T1.clone()),
                and!(T1.clone(), T0.clone())
            )),
            canonical(vec![vec![T0.clone(), T1.clone()]])
        );
    }

    #[test]
    fn simplify_in_empty_set_is_false() {
        assert_eq!(
            dnf(Term::is_in("age", vec![]).into()),
            Vec::<Vec<Term>>::new()
        );
    }

    #[test]
    fn simplify_not_in_empty_set_is_true() {
        assert_eq!(dnf(Term::not_in("age", vec![]).into()), vec![vec![]]);
    }

    // ---- Equivalence ------------------------------------------------------

    const KEYS: [&str; 3] = ["a", "b", "c"];

    /// Multi-valued: each attribute maps to zero or more values.
    type Assignment = HashMap<&'static str, Vec<i64>>;

    fn arb_term() -> impl Strategy<Value = Term> {
        (
            prop::sample::select(&KEYS[..]),
            any::<bool>(),
            prop::collection::vec(1i64..=3, 0..=3),
        )
            .prop_map(|(key, negated, values)| {
                Term::new(
                    key,
                    negated,
                    values.into_iter().map(Value::from).collect(),
                )
            })
    }

    fn arb_expr() -> impl Strategy<Value = Tree> {
        arb_term().prop_map(Tree::Term).prop_recursive(
            5,  // depth
            64, // total nodes
            3,  // children per node
            |inner| {
                prop_oneof![
                    inner.clone().prop_map(|e| Tree::Not(Box::new(e))),
                    prop::collection::vec(inner.clone(), 0..=3)
                        .prop_map(Tree::And),
                    prop::collection::vec(inner, 0..=3).prop_map(Tree::Or),
                ]
            },
        )
    }

    fn arb_assignment() -> impl Strategy<Value = Assignment> {
        prop::collection::vec(prop::collection::vec(1i64..=3, 0..=2), 3)
            .prop_map(|vs| KEYS.iter().copied().zip(vs).collect())
    }

    /// `∈`: some assigned value is in the set. `∉`: none is.
    fn eval_term(t: TermRef, a: &Assignment) -> bool {
        let hit = a[t.key]
            .iter()
            .any(|v| t.values.contains(&Value::Integer(*v)));
        hit != t.negated
    }

    /// Evaluates `expr` directly, as a stack machine over its post-order
    /// ops, to check normalization against.
    fn eval(expr: &BooleanExpr, a: &Assignment) -> bool {
        let mut stack: Vec<bool> = Vec::new();
        for op in expr.ops() {
            let value = match *op {
                Op::Term(ref term) => {
                    eval_term(term.resolve(expr.attributes()), a)
                }
                Op::Not => !stack.pop().unwrap(),
                Op::And(n) | Op::Or(n) => {
                    let operands = stack.split_off(stack.len() - n as usize);
                    if let Op::And(_) = op {
                        operands.into_iter().all(|v| v)
                    } else {
                        operands.into_iter().any(|v| v)
                    }
                }
            };
            stack.push(value);
        }
        let [value] = stack[..] else {
            panic!("one tree, got {stack:?}");
        };
        value
    }

    proptest! {
        /// The DNF, simplifications included, agrees with the original
        /// expression on every assignment.
        #[test]
        fn dnf_is_equivalent_to_expr(
            tree in arb_expr(),
            assignments in prop::collection::vec(arb_assignment(), 32),
        ) {
            let expr = BooleanExpr::from(tree);
            let d = DisjunctiveNormalForm::try_from(expr.clone()).unwrap();
            for a in &assignments {
                let dnf_holds = d
                    .0
                    .iter()
                    .any(|c| c.terms().iter().all(|t| eval_term(t.into(), a)));
                prop_assert_eq!(eval(&expr, a), dnf_holds, "assignment {:?}", a);
            }
        }
    }
}

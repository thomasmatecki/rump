//! BooleanExpr → DNF, the shape the index ingests.

use std::fmt;

use crate::core::expr::ast::{BooleanExpr, Op};
use crate::core::expr::error::ExprError;
use crate::core::index::MAX_TERMS_PER_KEY;
use crate::core::term::{Conjunction, Predicate, Set};

/// DNF is exponential in the worst case (`AND` of n two-way `OR`s yields 2ⁿ
/// conjunctions), so one query could otherwise exhaust CPU and memory. The
/// cap applies to the raw expansion, before simplification shrinks it.
pub const MAX_CONJUNCTIONS: usize = 10_000;

/// The deepest an expression may nest, counting each term and operator as
/// one level. Normalization recurses once per level, so this bounds its
/// stack: far deeper than any real rule, and on a 2 MB thread stack about a
/// fifth of what a debug build overflows at (a level takes about 1.6 KB
/// there, under 300 bytes in release). Checked before normalizing, and as a
/// decoded expression is built, so a client can't overflow the server's
/// stack.
pub const MAX_DEPTH: usize = 256;

/// An OR of conjunctions. Empty means `false`. A single empty conjunction
/// means `true`.
///
/// Each conjunction is [simplified](Conjunction::simplify) and canonical:
/// terms are sorted, values are sorted and deduplicated, there is at most one
/// `∉` term per key, no `∈` value is also excluded, and unsatisfiable
/// conjunctions are dropped. Two conjunctions are never identical. Terms' predicates
/// are [`Set`]s unless `P` says otherwise, e.g. `()` for atoms.
#[derive(Debug)]
pub struct DisjunctiveNormalForm<K, P = Set>(Vec<Conjunction<K, P>>);

impl<K, P> DisjunctiveNormalForm<K, P> {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// `true` means the expression is unsatisfiable, not vacuously true.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Conjunction<K, P>> {
        self.0.iter()
    }
}

/// Yields the conjunctions for [`ConjunctionIndex::insert`](crate::core::index::ConjunctionIndex::insert).
impl<K, P> IntoIterator for DisjunctiveNormalForm<K, P> {
    type Item = Conjunction<K, P>;
    type IntoIter = std::vec::IntoIter<Conjunction<K, P>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<K: Ord + Clone + fmt::Debug, P: Predicate + fmt::Debug>
    TryFrom<BooleanExpr<K, P>> for DisjunctiveNormalForm<K, P>
{
    type Error = ExprError;

    fn try_from(expr: BooleanExpr<K, P>) -> Result<Self, ExprError> {
        let mut ops = expr.into_ops();
        check_depth(&ops, MAX_DEPTH)?;
        let mut expander = Expander {
            next: ops.len(),
            ops: &mut ops,
        };
        let expansion = expander.expand(false)?;
        debug_assert_eq!(expander.next, 0, "one tree");
        let mut conjunctions: Vec<Conjunction<K, P>> = expansion
            .into_iter()
            .filter_map(|ids| {
                Conjunction::simplify(
                    ids.iter().map(|&i| ops[i as usize].term()),
                )
            })
            .collect();
        for c in &conjunctions {
            check_terms_per_key(c, MAX_TERMS_PER_KEY)?;
        }
        // Sorting brings duplicates together without copying any.
        conjunctions.sort_unstable();
        conjunctions.dedup();
        Ok(DisjunctiveNormalForm(conjunctions))
    }
}

/// Fails if the post-order `ops` nest deeper than `limit`, counting every
/// operator as a level, since `Expander::expand` recurses once for each.
/// Keeps each pending subtree's depth on a heap stack, so it can't overflow
/// on what it rejects.
fn check_depth<K, P>(ops: &[Op<K, P>], limit: usize) -> Result<(), ExprError> {
    let mut depths: Vec<usize> = Vec::new();
    for op in ops {
        let depth = match *op {
            Op::Term(_) => 1,
            Op::Not => 1 + depths.pop().expect("NOT has an operand"),
            Op::And(n) | Op::Or(n) => {
                let first = depths
                    .len()
                    .checked_sub(n as usize)
                    .expect("operator has its operands");
                1 + depths.drain(first..).max().unwrap_or(0)
            }
        };
        if depth > limit {
            return Err(ExprError::TooDeep { limit });
        }
        depths.push(depth);
    }
    debug_assert_eq!(depths.len(), 1, "one tree");
    Ok(())
}

/// Fails if `c` has more than `limit` `∈` terms on one key. Its terms are
/// sorted, so each key's are together.
fn check_terms_per_key<K: Eq, P>(
    c: &Conjunction<K, P>,
    limit: usize,
) -> Result<(), ExprError> {
    let too_many = c
        .terms()
        .chunk_by(|a, b| a.key == b.key)
        .any(|same_key| same_key.iter().filter(|t| !t.negated).count() > limit);
    if too_many {
        Err(ExprError::TooManyTermsOnKey { limit })
    } else {
        Ok(())
    }
}

/// Raw DNF: an OR of ANDs of the indices of the expression's `Op::Term`s.
/// Indices, because expanding an `AND` copies each left conjunction once
/// per right one.
type Expansion = Vec<Vec<u32>>;

/// Walks a [`BooleanExpr`]'s post-order `ops` from the end, which visits
/// the tree top-down: each operator, then its operands' subtrees, right to
/// left.
struct Expander<'a, K, P> {
    /// Its terms are negated in place as `expand` reaches them.
    ops: &'a mut [Op<K, P>],
    /// One past the next op to read.
    next: usize,
}

impl<K, P> Expander<'_, K, P> {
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

    use proptest::prelude::*;

    use super::*;
    use crate::core::expr::ast::{ExprBuilder, Tree};
    use crate::core::expr::grammar::ExprParser;
    use crate::core::term::{Interval, Term};

    impl Term {
        /// Flips `∈`/`∉`, as normalization does to a leaf under an odd
        /// number of `NOT`s.
        fn negate(mut self) -> Self {
            self.negated = !self.negated;
            self
        }
    }
    use crate::core::value::{Value, ValueRef};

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

    fn t0() -> Term {
        term!("age", In, 3)
    }
    fn t1() -> Term {
        term!("state", In, "NY")
    }
    fn t2() -> Term {
        term!("city", In, "NYC")
    }
    fn t3() -> Term {
        term!("country", In, "USA")
    }
    fn t4() -> Term {
        term!("gender", In, "F")
    }
    fn t5() -> Term {
        term!("income", In, 100000)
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
        assert_eq!(dnf(t0().into()), canonical(vec![vec![t0()]]));
    }

    #[test]
    fn dnf_from_not_in_term() {
        assert_eq!(dnf(not!(t0())), canonical(vec![vec![t0().negate()]]));
    }

    #[test]
    fn dnf_from_not_notin_term() {
        assert_eq!(dnf(not!(t0().negate())), canonical(vec![vec![t0()]]));
    }

    #[test]
    fn dnf_from_not_and() {
        assert_eq!(
            dnf(not!(and!(t0(), t1()))),
            canonical(vec![vec![t0().negate()], vec![t1().negate()]])
        );
    }

    #[test]
    fn dnf_from_not_or() {
        assert_eq!(
            dnf(not!(or!(t0(), t1()))),
            canonical(vec![vec![t0().negate(), t1().negate()]])
        );
    }

    #[test]
    fn dnf_from_not_or_and() {
        assert_eq!(
            dnf(not!(or!(and!(t0(), t1())))),
            canonical(vec![vec![t0().negate()], vec![t1().negate()]])
        );
    }

    #[test]
    fn dnf_from_not_and_or() {
        assert_eq!(
            dnf(not!(and!(or!(t0(), t1())))),
            canonical(vec![vec![t0().negate(), t1().negate()]])
        );
    }

    #[test]
    fn dnf_from_not_not_or() {
        assert_eq!(
            dnf(not!(not!(or!(t0(), t1())))),
            canonical(vec![vec![t0()], vec![t1()]])
        );
    }

    #[test]
    fn dnf_from_not_not_and() {
        assert_eq!(
            dnf(not!(not!(and!(t0(), t1())))),
            canonical(vec![vec![t0(), t1()]])
        );
    }

    #[test]
    fn dnf_from_nested_not_and_ors() {
        let expected = canonical(vec![
            vec![t0().negate(), t1().negate()],
            vec![t2().negate(), t3().negate()],
        ]);
        assert_eq!(dnf(not!(and!(or!(t0(), t1()), or!(t2(), t3())))), expected);
        // De Morgan applied by hand gives the same result.
        assert_eq!(
            dnf(or!(not!(or!(t0(), t1())), not!(or!(t2(), t3())))),
            expected
        );
    }

    #[test]
    fn dnf_from_nested_and_and_not_or() {
        assert_eq!(
            dnf(and!(and!(t0(), t1()), not!(or!(t2(), t3())))),
            canonical(vec![vec![t0(), t1(), t2().negate(), t3().negate(),]])
        );
    }

    #[test]
    fn dnf_from_and_of_ands() {
        // (A ∧ B) ∧ (C ∧ D) ∧ (E ∧ F) => A ∧ B ∧ C ∧ D ∧ E ∧ F
        assert_eq!(
            dnf(and!(and!(t0(), t1()), and!(t2(), t3()), and!(t4(), t5()),)),
            canonical(vec![vec![t0(), t1(), t2(), t3(), t4(), t5(),]])
        );
    }

    #[test]
    fn dnf_from_nested_ands_of_ands() {
        // A ∧ B ∧ (C ∧ D ∧ (E ∧ F)) => A ∧ B ∧ C ∧ D ∧ E ∧ F
        assert_eq!(
            dnf(and!(and!(t0(), t1(), and!(t2(), t3(), and!(t4(), t5())),))),
            canonical(vec![vec![t0(), t1(), t2(), t3(), t4(), t5(),]])
        );
    }

    #[test]
    fn dnf_from_and_of_ors_and_ands() {
        // ((A ∧ B) ∨ C) ∧ (D ∨ E ∨ F)
        //   => (A ∧ B ∧ D) ∨ (A ∧ B ∧ E) ∨ (A ∧ B ∧ F)
        //    ∨ (C ∧ D) ∨ (C ∧ E) ∨ (C ∧ F)
        assert_eq!(
            dnf(and!(or!(and!(t0(), t1()), t2()), or!(t3(), t4(), t5()),)),
            canonical(vec![
                vec![t0(), t1(), t3()],
                vec![t0(), t1(), t4()],
                vec![t0(), t1(), t5()],
                vec![t2(), t3()],
                vec![t2(), t4()],
                vec![t2(), t5()],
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

    /// `a = 1 AND (a = 1 AND ( … a = 1 … ))`, `levels` `AND`s deep, parsed.
    fn nested_ands(levels: usize) -> BooleanExpr {
        let text = format!(
            "{}a = 1{}",
            "a = 1 AND (".repeat(levels),
            ")".repeat(levels)
        );
        ExprParser::new().parse_str(&text).unwrap()
    }

    /// `NOT (a = 1 AND NOT (a = 1 AND … ))`: alternates `NOT` and `AND`, the
    /// two operators `expand` recurses through, `levels` operators deep.
    fn nested_nots_and_ands(levels: usize) -> BooleanExpr {
        let open = ["NOT (", "a = 1 AND ("];
        let text = format!(
            "{}a = 1{}",
            (0..levels).map(|i| open[i % 2]).collect::<String>(),
            ")".repeat(levels)
        );
        ExprParser::new().parse_str(&text).unwrap()
    }

    /// Runs `f` on a thread with a 2 MB stack, as a tokio worker has.
    fn on_small_stack<T: Send + 'static>(
        f: impl FnOnce() -> T + Send + 'static,
    ) -> T {
        std::thread::Builder::new()
            .stack_size(2 << 20)
            .spawn(f)
            .unwrap()
            .join()
            .unwrap()
    }

    #[test]
    fn nesting_too_deep_is_an_error() {
        let result = on_small_stack(|| {
            DisjunctiveNormalForm::try_from(nested_ands(100_000)).map(drop)
        });
        assert_eq!(result, Err(ExprError::TooDeep { limit: MAX_DEPTH }));
        let result = on_small_stack(|| {
            DisjunctiveNormalForm::try_from(nested_nots_and_ands(MAX_DEPTH))
                .map(drop)
        });
        assert_eq!(result, Err(ExprError::TooDeep { limit: MAX_DEPTH }));
    }

    /// A term is one level, so `MAX_DEPTH - 1` operators above it is the
    /// deepest allowed.
    #[test]
    fn nesting_up_to_the_limit_normalizes() {
        let len = on_small_stack(|| {
            DisjunctiveNormalForm::try_from(nested_ands(MAX_DEPTH - 1))
                .map(|dnf| dnf.len())
        });
        assert_eq!(len, Ok(1));
        let len = on_small_stack(|| {
            DisjunctiveNormalForm::try_from(nested_nots_and_ands(MAX_DEPTH - 1))
                .map(|dnf| dnf.len())
        });
        assert!(len.is_ok(), "{len:?}");
    }

    #[test]
    fn too_many_terms_on_one_key_is_an_error() {
        let expr = and!(term!("tag", In, "a"), term!("tag", In, "b"));
        let c = DisjunctiveNormalForm::try_from(BooleanExpr::from(expr))
            .unwrap()
            .0
            .remove(0);
        assert_eq!(check_terms_per_key(&c, 2), Ok(()));
        assert_eq!(
            check_terms_per_key(&c, 1),
            Err(ExprError::TooManyTermsOnKey { limit: 1 })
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
            dnf(or!(and!(term!("c", NotIn, 2), term!("c", In, 2)), t0())),
            vec![vec![t0()]]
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
            dnf(or!(and!(t0(), t1()), and!(t1(), t0()))),
            canonical(vec![vec![t0(), t1()]])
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

    // ---- Atoms ------------------------------------------------------------

    #[test]
    fn atoms_normalize_from_cnf() {
        // (x1 ∨ ¬x2) ∧ (x2 ∨ x3) ∧ (¬x1 ∨ ¬x3) ∧ (x1 ∨ x2 ∨ x3)
        let cnf: [&[(u32, bool)]; 4] = [
            &[(1, false), (2, true)],
            &[(2, false), (3, false)],
            &[(1, true), (3, true)],
            &[(1, false), (2, false), (3, false)],
        ];
        let mut b = ExprBuilder::<u32, ()>::new();
        for clause in cnf {
            for &(key, negated) in clause {
                b.term(Term {
                    key,
                    negated,
                    predicate: (),
                });
            }
            b.or(clause.len() as u32).unwrap();
        }
        b.and(cnf.len() as u32).unwrap();
        let dnf = DisjunctiveNormalForm::try_from(b.finish().unwrap()).unwrap();
        let disjuncts: Vec<String> =
            dnf.iter().map(|c| c.to_string()).collect();
        assert_eq!(disjuncts, ["1 ∧ 2 ∧ ¬3", "¬1 ∧ ¬2 ∧ 3"]);
    }

    // ---- Equivalence ------------------------------------------------------

    const KEYS: [&str; 3] = ["a", "b", "c"];

    /// Multi-valued: each attribute maps to zero or more values.
    type Assignment = HashMap<&'static str, Vec<i64>>;

    /// Values from `1..=3`; one term in three also holds a range over
    /// `0..=4`, possibly open-ended.
    fn arb_term() -> impl Strategy<Value = Term> {
        let end =
            || prop_oneof![1 => Just(None), 4 => (0i64..=4).prop_map(Some)];
        (
            prop::sample::select(&KEYS[..]),
            any::<bool>(),
            prop::collection::vec(1i64..=3, 0..=3),
            prop::option::weighted(0.33, (end(), end())),
        )
            .prop_map(|(key, negated, values, range)| {
                let mut term = Term::new(
                    key,
                    negated,
                    values.into_iter().map(Value::from).collect(),
                );
                let bounds = range.map(|(lo, hi)| {
                    (lo.unwrap_or(i64::MIN), hi.unwrap_or(i64::MAX))
                });
                term.predicate
                    .ranges
                    .extend(bounds.and_then(|(lo, hi)| Interval::new(lo, hi)));
                term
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

    /// Values from `0..=5`, so some fall outside the terms' ranges.
    fn arb_assignment() -> impl Strategy<Value = Assignment> {
        prop::collection::vec(prop::collection::vec(0i64..=5, 0..=2), 3)
            .prop_map(|vs| KEYS.iter().copied().zip(vs).collect())
    }

    /// `∈`: some assigned value is in the set. `∉`: none is.
    fn eval_term(t: &Term, a: &Assignment) -> bool {
        let hit = a[t.key.as_str()]
            .iter()
            .any(|&v| t.contains(ValueRef::Integer(v)));
        hit != t.negated
    }

    /// Evaluates `expr` directly, as a stack machine over its post-order
    /// ops, to check normalization against.
    fn eval(expr: &BooleanExpr, a: &Assignment) -> bool {
        let mut stack: Vec<bool> = Vec::new();
        for op in expr.ops() {
            let value = match *op {
                Op::Term(ref term) => eval_term(term, a),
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
                    .any(|c| c.terms().iter().all(|t| eval_term(t, a)));
                prop_assert_eq!(eval(&expr, a), dnf_holds, "assignment {:?}", a);
            }
        }
    }
}

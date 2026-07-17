use crate::boolean_expr::BooleanExpr;
use crate::{conjunct::Conjunction, match_list::Term};

/// An intermediate representation of a boolean expression in Negation Normal
///
/// Form (NNF), used as a stepping stone when converting a [`BooleanExpr`] to
/// [`DisjunctiveNormalForm`].
///
/// In NNF, negations are pushed down to the `Term` level (via De Morgan's
/// laws), so `Not` nodes no longer appear in the tree. Only `And`, `Or`, and
/// `Term` nodes remain, where a negated term is represented by flipping its
/// [`Operator`](crate::match_list::Operator) (e.g. `In` → `NotIn`).
///
/// # Example
///
/// The expression `NOT (age ∈ {3} AND state ∈ {NY})` is converted to NNF by
/// pushing the `NOT` inward:
///
/// ```text
/// BooleanExpr::Not(
///     BooleanExpr::And([
///         BooleanExpr::Term(age ∈ {3}),
///         BooleanExpr::Term(state ∈ {NY}),
///     ])
/// )
/// ```
///
/// becomes:
///
/// ```text
/// NegationNormalForm::Or([
///     NegationNormalForm::Term(age ∉ {3}),
///     NegationNormalForm::Term(state ∉ {NY}),
/// ])
/// ```
///
/// From NNF, [`normalize`](NegationNormalForm::normalize) distributes ANDs
/// over ORs to produce [`DisjunctiveNormalForm`] — a flat list of
/// [`Conjunction`]s ready for indexing.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum NegationNormalForm {
    Term(Term),
    And(Vec<NegationNormalForm>),
    Or(Vec<NegationNormalForm>),
}

impl From<BooleanExpr> for NegationNormalForm {
    fn from(expr: BooleanExpr) -> Self {
        match expr {
            BooleanExpr::Not(e) => match *e {
                BooleanExpr::Term(t) => NegationNormalForm::Term(t.negate()),
                BooleanExpr::Not(inner) => NegationNormalForm::from(*inner),
                // Apply De Morgan's laws
                BooleanExpr::And(es) => NegationNormalForm::Or(
                    es.into_iter()
                        .map(|e| {
                            let not_e = BooleanExpr::Not(Box::new(e));
                            NegationNormalForm::from(not_e)
                        })
                        .collect(),
                ),
                BooleanExpr::Or(es) => NegationNormalForm::And(
                    es.into_iter()
                        .map(|e| {
                            let not_e = BooleanExpr::Not(Box::new(e));
                            NegationNormalForm::from(not_e)
                        })
                        .collect(),
                ),
            },
            BooleanExpr::Term(t) => NegationNormalForm::Term(t),
            BooleanExpr::And(es) => NegationNormalForm::And(
                es.into_iter().map(NegationNormalForm::from).collect(),
            ),
            BooleanExpr::Or(es) => NegationNormalForm::Or(
                es.into_iter().map(NegationNormalForm::from).collect(),
            ),
        }
    }
}

impl NegationNormalForm {
    /// Convert this NNF expression to Disjunctive Normal Form by distributing
    /// ANDs over ORs. For `Or` nodes, normalizes each child independently. For
    /// `And` nodes, normalizes each child then pairwise applies
    /// [`distribute_and`](Self::distribute_and) via `reduce`.
    fn normalize(self) -> NegationNormalForm {
        match self {
            NegationNormalForm::Term(_) => self,
            NegationNormalForm::Or(es) => NegationNormalForm::Or(
                es.into_iter().map(Self::normalize).collect(),
            ),
            NegationNormalForm::And(es) => es
                .into_iter()
                .map(Self::normalize)
                .reduce(Self::distribute_and)
                .unwrap(),
        }
    }

    /// Recursively flatten nested `And`-in-`And` and `Or`-in-`Or` nodes in
    /// place. For example, `And([And([A, B]), C])` becomes `And([A, B, C])`.
    /// `Term` nodes are left unchanged.
    fn flatten_inplace(&mut self) {
        match self {
            NegationNormalForm::Term(_) => (),
            NegationNormalForm::Or(es) => {
                let ess = std::mem::take(es);

                for mut e in ess {
                    e.flatten_inplace();
                    match e {
                        NegationNormalForm::Or(inners) => es.extend(inners),
                        term => es.push(term),
                    }
                }
            }
            NegationNormalForm::And(es) => {
                let ess = std::mem::take(es);
                for mut e in ess {
                    e.flatten_inplace();
                    match e {
                        NegationNormalForm::And(inners) => es.extend(inners),
                        term => es.push(term),
                    }
                }
            }
        }
    }

    /// Compute the conjunction of `self` and `other`, distributing over any
    /// `Or` nodes to maintain DNF. If either operand is an `Or`, apply the
    /// distributive law: `(A ∨ B) ∧ C = (A ∧ C) ∨ (B ∧ C)`. Otherwise wraps
    /// both operands in an `And`. The result is flattened in place before
    /// returning.
    fn distribute_and(self, other: Self) -> NegationNormalForm {
        match (self, other) {
            (NegationNormalForm::Or(inners), rhs) => NegationNormalForm::Or(
                inners
                    .into_iter()
                    .map(|inner| inner.distribute_and(rhs.clone()))
                    .collect(),
            ),
            (lhs, NegationNormalForm::Or(inners)) => NegationNormalForm::Or(
                inners
                    .into_iter()
                    .map(|inner| lhs.clone().distribute_and(inner))
                    .collect(),
            ),
            (lhs, rhs) => NegationNormalForm::And(vec![lhs, rhs]),
        }
    }
}

#[derive(Debug, Clone)]
pub struct DisjunctiveNormalForm(Vec<Conjunction>);

impl DisjunctiveNormalForm {
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl From<BooleanExpr> for DisjunctiveNormalForm {
    /// Convert a boolean expression to disjunctive normal form (DNF).
    fn from(expr: BooleanExpr) -> Self {
        let mut normalized = NegationNormalForm::from(expr).normalize();

        normalized.flatten_inplace();

        DisjunctiveNormalForm(match normalized {
            NegationNormalForm::Term(t) => vec![Conjunction::new(vec![t])],
            NegationNormalForm::And(terms) => vec![into_conjunction(terms)],
            NegationNormalForm::Or(conjunctions) => conjunctions
                .into_iter()
                .map(|e| match e {
                    NegationNormalForm::Term(t) => Conjunction::new(vec![t]),
                    NegationNormalForm::And(terms) => into_conjunction(terms),
                    NegationNormalForm::Or(_) => unreachable!(),
                })
                .collect(),
        })
    }
}

fn into_conjunction(terms: Vec<NegationNormalForm>) -> Conjunction {
    Conjunction::new(
        terms
            .into_iter()
            .map(|t| match t {
                NegationNormalForm::Term(term) => term,
                _ => unreachable!(),
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {

    use std::vec;

    use crate::match_list::{Operator, Term};
    use lazy_static::lazy_static;

    use super::*;

    macro_rules! term {
    ($key:expr, $op:ident, $($val:expr),+ $(,)?) => {
        Term::new($key, Operator::$op, vec![$($val.into()),+])
    };
}

    macro_rules! and {
        ($($e:expr),+ $(,)?) => {
            BooleanExpr::And(vec![$($e.into()),+])
        };
    }

    macro_rules! or {
        ($($e:expr),+ $(,)?) => {
            BooleanExpr::Or(vec![$($e.into()),+])
        };
    }

    macro_rules! not {
        ($e:expr) => {
            BooleanExpr::Not(Box::new($e.into()))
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

    #[test]
    fn bool_expr_from_term() {
        let expr: BooleanExpr = T0.clone().into();
        assert_eq!(expr, BooleanExpr::Term(T0.clone()));
    }

    #[test]
    fn nnf_from_term() {
        let expr: BooleanExpr = T0.clone().into();
        let nnf = NegationNormalForm::from(expr);
        assert_eq!(nnf, NegationNormalForm::Term(T0.clone()));
    }

    #[test]
    fn nnf_from_not_notin_term() {
        let nnf = NegationNormalForm::from(not!(T0.clone()));
        assert_eq!(nnf, NegationNormalForm::Term(T0.negate()));
    }

    #[test]
    fn nnf_from_not_in_term() {
        let nnf = NegationNormalForm::from(not!(T0.clone()));
        assert_eq!(nnf, NegationNormalForm::Term(T0.negate()));
    }

    #[test]
    fn nnf_from_not_and() {
        let nnf = NegationNormalForm::from(not!(and!(T0.clone(), T1.clone())));
        assert_eq!(
            nnf,
            NegationNormalForm::Or(vec![
                NegationNormalForm::Term(T0.negate()),
                NegationNormalForm::Term(T1.negate()),
            ])
        );
    }

    #[test]
    fn nnf_from_not_or() {
        let nnf = NegationNormalForm::from(not!(or!(T0.clone(), T1.clone())));
        assert_eq!(
            nnf,
            NegationNormalForm::And(vec![
                NegationNormalForm::Term(T0.negate()),
                NegationNormalForm::Term(T1.negate()),
            ])
        );
    }

    #[test]
    fn nnf_from_not_or_and() {
        let nnf =
            NegationNormalForm::from(not!(or!(and!(T0.clone(), T1.clone()))));
        assert_eq!(
            nnf,
            NegationNormalForm::And(vec![NegationNormalForm::Or(vec![
                NegationNormalForm::Term(T0.negate()),
                NegationNormalForm::Term(T1.negate()),
            ])])
        );
    }

    #[test]
    fn nnf_from_not_and_or() {
        let nnf =
            NegationNormalForm::from(not!(and!(or!(T0.clone(), T1.clone()))));
        assert_eq!(
            nnf,
            NegationNormalForm::Or(vec![NegationNormalForm::And(vec![
                NegationNormalForm::Term(T0.negate()),
                NegationNormalForm::Term(T1.negate()),
            ])])
        );
    }

    #[test]
    fn nnf_from_not_not_or() {
        let nnf =
            NegationNormalForm::from(not!(not!(or!(T0.clone(), T1.clone()))));
        assert_eq!(
            nnf,
            NegationNormalForm::Or(vec![
                NegationNormalForm::Term(T0.clone()),
                NegationNormalForm::Term(T1.clone()),
            ])
        );
    }

    #[test]
    fn nnf_from_not_not_and() {
        let nnf =
            NegationNormalForm::from(not!(not!(and!(T0.clone(), T1.clone()))));
        assert_eq!(
            nnf,
            NegationNormalForm::And(vec![
                NegationNormalForm::Term(T0.clone()),
                NegationNormalForm::Term(T1.clone()),
            ])
        );
    }

    #[test]
    fn nnf_from_nested_not_and_ors() {
        let nnf0 = NegationNormalForm::from(not!(and!(
            or!(T0.clone(), T1.clone()),
            or!(T2.clone(), T3.clone())
        )));
        let nnf1 = NegationNormalForm::from(or!(
            not!(or!(T0.clone(), T1.clone())),
            not!(or!(T2.clone(), T3.clone()))
        ));

        assert_eq!(nnf0, nnf1);
        assert_eq!(
            nnf0,
            NegationNormalForm::Or(vec![
                NegationNormalForm::And(vec![
                    NegationNormalForm::Term(T0.negate()),
                    NegationNormalForm::Term(T1.negate()),
                ]),
                NegationNormalForm::And(vec![
                    NegationNormalForm::Term(T2.negate()),
                    NegationNormalForm::Term(T3.negate()),
                ]),
            ])
        );
    }

    #[test]
    fn nnf_from_nested_and_and_not_or() {
        let nnf = NegationNormalForm::from(and!(
            and!(T0.clone(), T1.clone()),
            not!(or!(T2.clone(), T3.clone()))
        ));
        assert_eq!(
            nnf,
            NegationNormalForm::And(vec![
                NegationNormalForm::And(vec![
                    NegationNormalForm::Term(T0.clone()),
                    NegationNormalForm::Term(T1.clone()),
                ]),
                NegationNormalForm::And(vec![
                    NegationNormalForm::Term(T2.negate()),
                    NegationNormalForm::Term(T3.negate()),
                ]),
            ])
        );
    }

    #[test]
    fn flattened_and_of_ands_nnf() {
        // (A ∧ B) ∧ (C ∧ D) ∧ (E ∧ F) => A ∧ B ∧ C ∧ D ∧ E ∧ F
        let mut nnf = NegationNormalForm::And(vec![
            NegationNormalForm::And(vec![
                NegationNormalForm::Term(T0.clone()),
                NegationNormalForm::Term(T1.clone()),
            ]),
            NegationNormalForm::And(vec![
                NegationNormalForm::Term(T2.clone()),
                NegationNormalForm::Term(T3.clone()),
            ]),
            NegationNormalForm::And(vec![
                NegationNormalForm::Term(T4.clone()),
                NegationNormalForm::Term(T5.clone()),
            ]),
        ]);

        nnf.flatten_inplace();

        assert_eq!(
            nnf,
            NegationNormalForm::And(vec![
                // Note the ordering changed, but the nesting is gone
                NegationNormalForm::Term(T0.clone()),
                NegationNormalForm::Term(T1.clone()),
                NegationNormalForm::Term(T2.clone()),
                NegationNormalForm::Term(T3.clone()),
                NegationNormalForm::Term(T4.clone()),
                NegationNormalForm::Term(T5.clone()),
            ])
        );
    }

    #[test]
    fn flattened_nested_ands_of_ands_nnf() {
        // (A ∧ B) ∧ (C ∧ D) ∧ (E ∧ F) => A ∧ B ∧ C ∧ D ∧ E ∧ F
        let mut nnf =
            NegationNormalForm::And(vec![NegationNormalForm::And(vec![
                NegationNormalForm::Term(T0.clone()),
                NegationNormalForm::Term(T1.clone()),
                NegationNormalForm::And(vec![
                    NegationNormalForm::Term(T2.clone()),
                    NegationNormalForm::Term(T3.clone()),
                    NegationNormalForm::And(vec![
                        NegationNormalForm::Term(T4.clone()),
                        NegationNormalForm::Term(T5.clone()),
                    ]),
                ]),
            ])]);

        nnf.flatten_inplace();

        assert_eq!(
            nnf,
            NegationNormalForm::And(vec![
                // Note the ordering changed, but the nesting is gone
                NegationNormalForm::Term(T0.clone()),
                NegationNormalForm::Term(T1.clone()),
                NegationNormalForm::Term(T2.clone()),
                NegationNormalForm::Term(T3.clone()),
                NegationNormalForm::Term(T4.clone()),
                NegationNormalForm::Term(T5.clone()),
            ])
        );
    }

    #[test]
    fn flattened_and_of_ors_and_ands_nnf() {
        let nnf_l = NegationNormalForm::Or(vec![
            NegationNormalForm::And(vec![
                NegationNormalForm::Term(T0.clone()),
                NegationNormalForm::Term(T1.clone()),
            ]),
            NegationNormalForm::Term(T2.clone()),
        ]);

        let nnf_r = NegationNormalForm::Or(vec![
            NegationNormalForm::Term(T3.clone()),
            NegationNormalForm::Term(T4.clone()),
            NegationNormalForm::Term(T5.clone()),
        ]);

        let result = nnf_l.distribute_and(nnf_r);

        println!("Result: {:#?}", result);
    }

    //    #[test]
    //    fn flattened_and_of_ors_and_ands_nnf() {
    //        // (A ∧ B) ∧ (C ∧ D) ∧ (E v F) => A ∧ B ∧ C ∧ D ∧ (E v F)
    //        let mut nnf = NegationNormalForm::And(vec![
    //            NegationNormalForm::And(vec![
    //                NegationNormalForm::Term(T0.clone()),
    //                NegationNormalForm::Term(T1.clone()),
    //            ]),
    //            NegationNormalForm::And(vec![
    //                NegationNormalForm::Term(T2.clone()),
    //                NegationNormalForm::Term(T3.clone()),
    //            ]),
    //            NegationNormalForm::Or(vec![
    //                NegationNormalForm::Term(T4.clone()),
    //                NegationNormalForm::Term(T5.clone()),
    //            ]),
    //        ]);
    //
    //        flatten_nnf_inplace(&mut nnf);
    //        assert_eq!(
    //            nnf,
    //            NegationNormalForm::And(vec![
    //                NegationNormalForm::Term(T3.clone()),
    //                NegationNormalForm::Or(vec![
    //                    NegationNormalForm::Term(T4.clone()),
    //                    NegationNormalForm::Term(T5.clone()),
    //                ]),
    //                NegationNormalForm::Term(T2.clone()),
    //                NegationNormalForm::Term(T0.clone()),
    //                NegationNormalForm::Term(T1.clone()),
    //            ])
    //        );
    //    }

    //    #[test]
    //    fn flatten_foils_anded_ors_nnf() {
    //        // ((B v C) ∧ (D v E)) => (B ∧ D) v (B ∧ E) v (C ∧ D) v (C ∧ E)
    //
    //        let mut nnf = NegationNormalForm::And(vec![
    //            NegationNormalForm::Or(vec![
    //                NegationNormalForm::Term(T1.clone()),
    //                NegationNormalForm::Term(T2.clone()),
    //            ]),
    //            NegationNormalForm::Or(vec![
    //                NegationNormalForm::Term(T3.clone()),
    //                NegationNormalForm::Term(T4.clone()),
    //            ]),
    //        ]);
    //
    //        flatten_nnf_inplace(&mut nnf);
    //
    //        assert_eq!(nnf, NegationNormalForm::Or(vec![]));
    //    }
    //
    //    #[test]
    //    fn flatten_distributes_ands_to_or_nnf() {
    //        // (A ∧ (B v C)) => (A ∧ B) v (A ∧ C)
    //        // (A ∧ B ∧ (C v D)) => (A ∧ B ∧ C) v (A ∧ B ∧ D)
    //
    //        let mut nnf = NegationNormalForm::And(vec![
    //            NegationNormalForm::Term(T1.clone()),
    //            NegationNormalForm::Term(T2.clone()),
    //            NegationNormalForm::Or(vec![
    //                NegationNormalForm::Term(T3.clone()),
    //                NegationNormalForm::Term(T4.clone()),
    //            ]),
    //        ]);
    //
    //        flatten_nnf_inplace(&mut nnf);
    //
    //        assert_eq!(
    //            nnf,
    //            NegationNormalForm::Or(vec![
    //                NegationNormalForm::And(vec![
    //                    NegationNormalForm::Term(T1.clone()),
    //                    NegationNormalForm::Term(T2.clone()),
    //                    NegationNormalForm::Term(T3.clone()),
    //                ]),
    //                NegationNormalForm::And(vec![
    //                    NegationNormalForm::Term(T1.clone()),
    //                    NegationNormalForm::Term(T2.clone()),
    //                    NegationNormalForm::Term(T4.clone()),
    //                ]),
    //            ])
    //        );
    //    }

    //   #[test]
    //   fn flatten_ands_and_or_nnf() {
    //       // (A ∧ B ∧ C ∧ D) ∧ (E v F)
    //       let mut nnf = NegationNormalForm::And(vec![
    //           NegationNormalForm::Term(T0.clone()),
    //           NegationNormalForm::Term(T1.clone()),
    //           NegationNormalForm::Term(T2.clone()),
    //           NegationNormalForm::Term(T3.clone()),
    //           NegationNormalForm::Or(vec![
    //               NegationNormalForm::Term(T4.clone()),
    //               NegationNormalForm::Term(T5.clone()),
    //           ]),
    //       ]);

    //       flatten_nnf_inplace(&mut nnf);

    //       assert_eq!(
    //           nnf,
    //           NegationNormalForm::And(vec![
    //               NegationNormalForm::Term(T3.clone()),
    //               NegationNormalForm::Or(vec![
    //                   NegationNormalForm::Term(T4.clone()),
    //                   NegationNormalForm::Term(T5.clone()),
    //               ]),
    //               NegationNormalForm::Term(T2.clone()),
    //               NegationNormalForm::Term(T0.clone()),
    //               NegationNormalForm::Term(T1.clone()),
    //           ])
    //       );
    //   }

    //   #[test]
    //   fn flattened_and_with_or_nnf() {
    //       // (A v B) ∧ (C v D)
    //       // (A ∧ (C v D)) v (B ∧ (C v D))
    //       // (A ∧ C) v (A ∧ D) v (B ∧ C) v (B ∧ D)

    //       let mut nnf = NegationNormalForm::And(vec![
    //           NegationNormalForm::Or(vec![
    //               NegationNormalForm::Term(T1.clone()),
    //               NegationNormalForm::Term(T2.clone()),
    //           ]),
    //           NegationNormalForm::Or(vec![
    //               NegationNormalForm::Term(T1.clone()),
    //               NegationNormalForm::Term(T2.clone()),
    //           ]),
    //       ]);

    //       flatten_nnf_inplace(&mut nnf);
    //   }

    //    #[test]
    //    fn flattened_and_of_ors_nnf() {
    //        // (A v B) ∧ (C v D)
    //        // (A ∧ C) v (B ∧ C) v (A ∧ D) v (B ∧ D)
    //
    //        let mut nnf = NegationNormalForm::And(vec![
    //            NegationNormalForm::Or(vec![
    //                NegationNormalForm::Term(T1.clone()),
    //                NegationNormalForm::Term(T2.clone()),
    //            ]),
    //            NegationNormalForm::Or(vec![
    //                NegationNormalForm::Term(T3.clone()),
    //                NegationNormalForm::Term(T4.clone()),
    //            ]),
    //        ]);
    //
    //        flatten_nnf_inplace(&mut nnf);
    //    }
}

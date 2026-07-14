/// The process to prep a boolean expression for use in the inverted index is as
/// follows:
///
/// 1: Convert the boolean expression to Negation Normal Form (NNF).  This
/// involves pushing NOT operators down to the term level and applying De
/// Morgan's laws.  
///
/// 2: Flatten the NNF by merging nested ANDs and ORs. This simplifies the
/// structure of the expression and makes it easier to convert to DNF.  
///
/// 3: Convert the flattened NNF to Disjunctive Normal Form (DNF). This involves
/// distributing ANDs over ORs to get a disjunction
pub mod normalize;
pub mod parse;

use lalrpop_util::lalrpop_mod;

use crate::match_list::Term;

lalrpop_mod!(pub grammar, "/boolean_expr/grammar.rs");

#[derive(Debug, PartialEq, Eq)]
enum BooleanExpr {
    Term(Term),
    Not(Box<BooleanExpr>),
    And(Vec<BooleanExpr>),
    Or(Vec<BooleanExpr>),
}

impl BooleanExpr {}

impl From<Term> for BooleanExpr {
    fn from(t: Term) -> Self {
        BooleanExpr::Term(t)
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    use lazy_static::lazy_static;
    use std::vec;

    use crate::{
        match_list::{Operator, Term},
        term,
    };

    lazy_static! {
        static ref T0: Term = term!("age", In, 3);
    }

    #[test]
    fn bool_expr_from_term() {
        let expr: BooleanExpr = T0.clone().into();
        assert_eq!(expr, BooleanExpr::Term(T0.clone()));
    }
}

/// The process to prep a boolean expression for use in the inverted index is as
/// follows:
///
/// 1: Convert the boolean expression to Negation Normal Form (NNF).  Push NOT
/// operators down to the term level and apply De Morgan's laws.  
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
pub enum BooleanExpr {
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

    use crate::boolean_expr::normalize::DisjunctiveNormalForm;
    use crate::match_list::{Operator, Value};

    #[test]
    fn bool_expr_from_term() {
        let t0 = Term::new("age", Operator::In, vec![Value::Integer(3)]);
        let expr: BooleanExpr = t0.clone().into();
        assert_eq!(expr, BooleanExpr::Term(t0.clone()));
    }

    #[test]
    fn normailize_grouped_or_and_expression_to_dnf() {
        let s =
            "(age=3 OR age=4) AND event_id IN {'purchase','visit','checkout'}";
        let expr = grammar::ExprParser::new().parse(s);

        let dnf = DisjunctiveNormalForm::from(expr.unwrap());

        print!("{:?}", dnf);

        assert_eq!(dnf.len(), 2);
    }
}

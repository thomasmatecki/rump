//! The expression tree, shared by the grammar and normalization.

use crate::core::term::Term;

/// Expression tree as parsed. The grammar extends a chain like `a OR b OR c`
/// into one n-ary node, so depth grows only with parentheses and `NOT`.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum BooleanExpr {
    Term(Term),
    Not(Box<BooleanExpr>),
    And(Vec<BooleanExpr>),
    Or(Vec<BooleanExpr>),
}

impl From<Term> for BooleanExpr {
    fn from(t: Term) -> Self {
        BooleanExpr::Term(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::core::assignment::Value;

    #[test]
    fn bool_expr_from_term() {
        let t0 = Term::is_in("age", vec![Value::Integer(3)]);
        let expr: BooleanExpr = t0.clone().into();
        assert_eq!(expr, BooleanExpr::Term(t0.clone()));
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum Scalar {
    String(String),
    Integer(i64),
    //    Float(f64),
    //    Boolean(bool),
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum Operand {
    Scalar(Scalar),
    Set(Vec<Scalar>),
    Field(String),
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum Operator {
    In,
    NotIn,
    Eq,
    NotEq,
}

pub struct Clause {
    pub lhs: Operand,
    pub op: Operator,
    pub rhs: Operand,
}

#[cfg(test)]
mod tests {

    use super::*;

    use crate::boolean_expr::grammar;

    #[test]
    fn parse_num() {
        assert!(grammar::IntParser::new().parse("22").is_ok());
    }

    #[test]
    fn parse_str() {
        assert!(grammar::StrParser::new().parse("'foo'").is_ok());
    }

    #[test]
    fn parse_str_value() {
        assert!(grammar::ScalarParser::new().parse("'foo'").is_ok());
    }

    #[test]
    fn parse_num_set() {
        let s = grammar::ScalarSetParser::new().parse("{22}");
        assert!(s.is_ok());

        let s = s.unwrap();
        assert_eq!(s.len(), 1);
        assert!(s.contains(&Scalar::Integer(22)));
    }

    #[test]
    fn parse_str_set() {
        let s = grammar::ScalarSetParser::new().parse("{'foo'}");
        assert!(s.is_ok());

        let s = s.unwrap();
        assert_eq!(s.len(), 1);
        assert!(s.contains(&Scalar::String("foo".to_string())));
    }

    #[test]
    fn parse_str_set_multiple() {
        let s = grammar::ScalarSetParser::new().parse("{'foo', 'bar'}");
        assert!(s.is_ok());

        let s = s.unwrap();
        assert_eq!(s.len(), 2);
        assert!(s.contains(&Scalar::String("foo".to_string())));
        assert!(s.contains(&Scalar::String("bar".to_string())));
    }

    #[test]
    fn parse_field() {
        let s = grammar::FieldParser::new().parse("foo");
        assert!(s.is_ok());

        let s = s.unwrap();
        assert_eq!(s, "foo".to_string());
    }

    #[test]
    fn parse_in_set_clause() {
        let s = grammar::ClauseParser::new().parse("age IN {1,2,3}");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Field("age".to_string()));
        assert_eq!(s.op, Operator::In);
        assert_eq!(
            s.rhs,
            Operand::Set(vec![
                Scalar::Integer(1),
                Scalar::Integer(2),
                Scalar::Integer(3),
            ])
        );
    }

    #[test]
    fn parse_not_in_set_clause() {
        let s = grammar::ClauseParser::new().parse("age NOT IN {1,2,3}");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Field("age".to_string()));
        assert_eq!(s.op, Operator::NotIn);
        assert_eq!(
            s.rhs,
            Operand::Set(vec![
                Scalar::Integer(1),
                Scalar::Integer(2),
                Scalar::Integer(3),
            ])
        );
    }

    #[test]
    fn parse_value_equal_field_clause() {
        let s = grammar::ClauseParser::new().parse("3 = age");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Scalar(Scalar::Integer(3)));
        assert_eq!(s.op, Operator::Eq);
        assert_eq!(s.rhs, Operand::Field("age".to_string()));
    }

    #[test]
    fn parse_value_equal_field_clause_no_whitespace() {
        let s = grammar::ClauseParser::new().parse("3=age");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Scalar(Scalar::Integer(3)));
        assert_eq!(s.op, Operator::Eq);
        assert_eq!(s.rhs, Operand::Field("age".to_string()));
    }

    #[test]
    fn parse_field_equal_value_clause() {
        let s = grammar::ClauseParser::new().parse("age=3");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Field("age".to_string()));
        assert_eq!(s.op, Operator::Eq);
        assert_eq!(s.rhs, Operand::Scalar(Scalar::Integer(3)));
    }

    #[test]
    fn parse_field_not_equal_value_clause() {
        let s = grammar::ClauseParser::new().parse("age!=3");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Field("age".to_string()));
        assert_eq!(s.op, Operator::NotEq);
        assert_eq!(s.rhs, Operand::Scalar(Scalar::Integer(3)));
    }

    #[test]
    fn parse_value_not_equal_field_clause() {
        let s = grammar::ClauseParser::new().parse("3!=age");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Scalar(Scalar::Integer(3)));
        assert_eq!(s.op, Operator::NotEq);
        assert_eq!(s.rhs, Operand::Field("age".to_string()));
    }

    #[test]
    fn parse_not_field_equal_value_clause() {
        let s = grammar::ClauseParser::new().parse("NOT age=3");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Field("age".to_string()));
        assert_eq!(s.op, Operator::NotEq);
        assert_eq!(s.rhs, Operand::Scalar(Scalar::Integer(3)));
    }

    #[test]
    fn parse_not_field_not_equal_value_clause() {
        let s = grammar::ClauseParser::new().parse("NOT age!=3");
        assert!(s.is_ok());

        let s = s.unwrap();
        // Double negation cancels out.
        assert_eq!(s.lhs, Operand::Field("age".to_string()));
        assert_eq!(s.op, Operator::Eq);
        assert_eq!(s.rhs, Operand::Scalar(Scalar::Integer(3)));
    }

    #[test]
    fn parse_field_equal_set_clause() {
        let s = grammar::ClauseParser::new().parse("event_ids={42,23,235}");
        assert!(s.is_ok());

        let s = s.unwrap();
        // Double negation cancels out.
        assert_eq!(s.lhs, Operand::Field("event_ids".to_string()));
        assert_eq!(s.op, Operator::Eq);

        assert_eq!(
            s.rhs,
            Operand::Set(vec![
                Scalar::Integer(42),
                Scalar::Integer(23),
                Scalar::Integer(235),
            ])
        );
    }
}

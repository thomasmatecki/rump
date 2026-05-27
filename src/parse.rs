#[derive(Debug)]
enum Value {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Set(Vec<Value>),
    Field(String),
}

#[derive(Debug)]
enum Operator {
    Equal,
    In,
    LessThan,
    GreaterThanOrEqual,
}

#[derive(Debug)]
enum Term {
    Or(Vec<Term>),
    And(Vec<Term>),
    Not(Box<Term>),
    Relation(Value, Operator, Value),
    //? Requirement(Value::Field)
}

// Lisp-style prefix DSL for Value terms used by the `term!` macro.
// Examples:
// - (field "age")
// - (int 3)
// - (string "NY")
// - (set (int 2) (int 3))
macro_rules! value {
    ((field $name:expr)) => {
        Value::Field($name.to_string())
    };
    ((string $s:expr)) => {
        Value::String($s.to_string())
    };
    ((int $i:expr)) => {
        Value::Integer($i)
    };
    ((float $f:expr)) => {
        Value::Float($f)
    };
    ((bool $b:expr)) => {
        Value::Boolean($b)
    };
    ((set $(($($item:tt)+))+)) => {
        Value::Set(vec![$(value!(($($item)+))),+])
    };
}

// Lisp-style prefix DSL for Terms.
// Examples:
// - (and (<term>) (<term>) ...)
// - (or (<term>) (<term>) ...)
// - (not (<term>))
// - (= (<value>) (<value>))
// - (in (<value>) (<value>))
// - (< (<value>) (<value>))
// - (>= (<value>) (<value>))
macro_rules! term {
    ((and $(($($inner:tt)+))+)) => {
        Term::And(vec![$(term!(($($inner)+))),+])
    };
    ((or $(($($inner:tt)+))+)) => {
        Term::Or(vec![$(term!(($($inner)+))),+])
    };
    ((not ($($inner:tt)+))) => {
        Term::Not(Box::new(term!(($($inner)+))))
    };
//    ((eq ($($lhs:tt)+) ($($rhs:tt)+))) => {
//        Term::Relation(value!(($($lhs)+)), Operator::Equal, value!(($($rhs)+)))
//    };
    ((C ($($lhs:tt)+) ($($rhs:tt)+))) => {
        Term::Relation(value!(($($lhs)+)), Operator::In, value!(($($rhs)+)))
    };
//    ((lt ($($lhs:tt)+) ($($rhs:tt)+))) => {
//        Term::Relation(value!(($($lhs)+)), Operator::LessThan, value!(($($rhs)+)))
//    };
//    ((gte ($($lhs:tt)+) ($($rhs:tt)+))) => {
//        Term::Relation(
//            value!(($($lhs)+)),
//            Operator::GreaterThanOrEqual,
//            value!(($($rhs)+)),
//        )
//    };
}

use super::*;
use crate::operator_value::{LiteralSign, Value};

#[test]
fn zero_is_only_erasing_on_the_left_of_division() {
    let zero = Some(Integer::Signed(0));
    let range = TextRange::default();
    assert!(check(range, ArithOp::Mul, zero, zero).is_some());
    assert!(check(range, ArithOp::Div, zero, None).is_some());
    assert!(check(range, ArithOp::Div, None, zero).is_none());
    assert!(check(range, ArithOp::Add, zero, None).is_none());
}

#[test]
fn overloaded_multiplication_requires_a_literal_zero_and_matching_output() {
    use whippy_evidence::{Origin, Type};

    let custom = Type::Adt {
        origin: Origin::Dependency,
        path: "Vec1".into(),
        arguments: Vec::new(),
    };
    let different = Type::Adt {
        origin: Origin::Dependency,
        path: "Vec1".into(),
        arguments: vec![Type::Integer("i32".into())],
    };
    let zero = Value::IntegerLiteral {
        magnitude: 0,
        sign: LiteralSign::Positive,
    };
    let range = TextRange::default();

    assert!(
        check_overloaded_product(
            range,
            &Type::Integer("i32".into()),
            &custom,
            &custom,
            Some(&zero),
            None,
        )
        .is_some()
    );
    assert!(
        check_overloaded_product(
            range,
            &custom,
            &Type::Integer("i32".into()),
            &custom,
            None,
            Some(&zero),
        )
        .is_some()
    );
    assert!(
        check_overloaded_product(
            range,
            &Type::Integer("i32".into()),
            &custom,
            &different,
            Some(&zero),
            None,
        )
        .is_none()
    );
    let calculated_zero = Value::Calculated {
        op: ArithOp::Add,
        lhs: Box::new(Value::IntegerLiteral {
            magnitude: 0,
            sign: LiteralSign::Positive,
        }),
        rhs: Box::new(Value::IntegerLiteral {
            magnitude: 0,
            sign: LiteralSign::Positive,
        }),
    };
    assert!(
        check_overloaded_product(
            range,
            &Type::Integer("i32".into()),
            &custom,
            &custom,
            Some(&calculated_zero),
            None,
        )
        .is_none()
    );
}

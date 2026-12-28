use super::{
    evaluate,
    IntegerBytes::{Signed, Unsigned},
};
use ra_ap_syntax::ast::ArithOp;
use whippy_evidence::Constant::{Integer, Unknown};

#[test]
fn shifts_use_the_left_type_and_reject_invalid_counts() {
    assert_eq!(
        evaluate(ArithOp::Shl, 128, 1, Some(Unsigned(1))),
        Integer(0)
    );
    assert_eq!(
        evaluate(ArithOp::Shl, 128, 1, Some(Unsigned(2))),
        Integer(256)
    );
    assert_eq!(
        evaluate(ArithOp::Shl, 64, 1, Some(Signed(1))),
        Integer(-128)
    );
    assert_eq!(
        evaluate(ArithOp::Shr, -128, 1, Some(Signed(1))),
        Integer(-64)
    );
    assert_eq!(evaluate(ArithOp::Shr, 1, 8, Some(Unsigned(1))), Unknown);
    assert_eq!(evaluate(ArithOp::Shl, 1, 127, Some(Unsigned(16))), Unknown);
    assert_eq!(evaluate(ArithOp::Shl, 1, 3, Some(Unsigned(3))), Unknown);
    assert_eq!(evaluate(ArithOp::Shl, 1, 3, None), Unknown);
}

#[test]
fn evaluates_integer_bitwise_and_shift_constant_expressions() {
    assert_eq!(evaluate(ArithOp::Shl, 1, 3, Some(Signed(16))), Integer(8));
    assert_eq!(evaluate(ArithOp::Shr, 8, 2, Some(Signed(16))), Integer(2));
    assert_eq!(
        evaluate(ArithOp::BitAnd, 12, 10, Some(Signed(16))),
        Integer(8)
    );
    assert_eq!(
        evaluate(ArithOp::BitOr, 8, 2, Some(Signed(16))),
        Integer(10)
    );
    assert_eq!(
        evaluate(ArithOp::BitXor, 12, 10, Some(Signed(16))),
        Integer(6)
    );
    assert_eq!(evaluate(ArithOp::Shl, 1, -1, Some(Signed(16))), Unknown);
    assert_eq!(evaluate(ArithOp::Shl, 1, 128, Some(Signed(16))), Unknown);
}

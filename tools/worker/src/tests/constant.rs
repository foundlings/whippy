use super::evaluate;
use ra_ap_syntax::ast::ArithOp;

#[test]
fn evaluates_integer_bitwise_and_shift_constant_expressions() {
    assert_eq!(evaluate(ArithOp::Shl, 1, 3), Some(8));
    assert_eq!(evaluate(ArithOp::Shr, 8, 2), Some(2));
    assert_eq!(evaluate(ArithOp::BitAnd, 12, 10), Some(8));
    assert_eq!(evaluate(ArithOp::BitOr, 8, 2), Some(10));
    assert_eq!(evaluate(ArithOp::BitXor, 12, 10), Some(6));
    assert_eq!(evaluate(ArithOp::Shl, 1, -1), None);
    assert_eq!(evaluate(ArithOp::Shl, 1, 128), None);
}

use super::*;

#[test]
fn zero_is_only_erasing_on_the_left_of_division() {
    let zero = Some(Integer::Signed(0));
    let range = TextRange::default();
    assert!(check(range, ArithOp::Mul, zero, zero).is_some());
    assert!(check(range, ArithOp::Div, zero, None).is_some());
    assert!(check(range, ArithOp::Div, None, zero).is_none());
    assert!(check(range, ArithOp::Add, zero, None).is_none());
}

use super::*;

#[test]
fn observes_identity_and_preserves_the_bit_shift_exception() {
    let zero = Some(Integer::Signed(0));
    let one = Some(Integer::Signed(1));
    let two = Some(Integer::Signed(2));
    let range = TextRange::default();
    assert!(check(range, ArithOp::Add, None, zero, || false).is_some());
    assert!(check(range, ArithOp::Shl, one, zero, || false).is_none());
    assert!(check(range, ArithOp::Shr, one, zero, || false).is_some());
    assert!(check(range, ArithOp::Rem, two, one, || false).is_none());
    assert!(check(range, ArithOp::Rem, one, two, || false).is_some());
}

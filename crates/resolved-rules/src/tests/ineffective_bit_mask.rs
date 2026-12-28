use super::*;
#[test]
fn checks_only_the_bits_below_the_boundary() {
    let mut p = Proven {
        operation: Operation::Xor,
        mask: 3,
        value: 12,
        test: Test::Below(12),
    };
    let range = TextRange::default();
    assert!(check(&p, range).is_some());
    p.mask = 4;
    assert!(check(&p, range).is_none());
    p.mask = 0;
    p.test = Test::AtLeast(0);
    assert!(check(&p, range).is_none());
}

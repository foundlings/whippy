use super::*;
#[test]
fn excludes_possible_values_and_preserves_polarity() {
    let mut p = Proven {
        operation: Operation::And,
        mask: 6,
        value: 2,
        test: Test::Equal,
    };
    let range = TextRange::default();
    assert!(check(&p, range, Verdict::Evaluated).is_none());
    p.value = 3;
    assert_eq!(
        check(&p, range, Verdict::Evaluated).map(|c| c.message),
        Some("this comparison is always false")
    );
    p.test = Test::Unequal;
    assert_eq!(
        check(&p, range, Verdict::Evaluated).map(|c| c.message),
        Some("this comparison is always true")
    );
    p.operation = Operation::Xor;
    assert!(check(&p, range, Verdict::Evaluated).is_none());
}

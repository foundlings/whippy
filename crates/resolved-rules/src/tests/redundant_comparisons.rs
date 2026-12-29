use super::*;

#[test]
fn identifies_the_inclusive_side_when_bounds_are_equal() {
    let pair = Comparison {
        range: Default::default(),
        lhs: Ordering::Greater,
        rhs: Ordering::Greater,
        left_strict: false,
        right_strict: true,
        constants: std::cmp::Ordering::Equal,
    };
    assert_eq!(
        check(pair).map(|candidate| candidate.message),
        Some("left-hand side of `&&` operator has no effect")
    );
    assert_eq!(
        check(Comparison {
            left_strict: true,
            right_strict: false,
            ..pair
        })
        .map(|candidate| candidate.message),
        Some("right-hand side of `&&` operator has no effect")
    );
    assert!(
        check(Comparison {
            rhs: Ordering::Less,
            ..pair
        })
        .is_none()
    );
}

use super::*;

#[test]
fn recognizes_crossed_bounds_in_either_direction() {
    let pair = Comparison {
        range: Default::default(),
        lhs: Ordering::Less,
        rhs: Ordering::Greater,
        left_strict: true,
        right_strict: true,
        constants: std::cmp::Ordering::Less,
    };
    assert!(check(pair).is_some());
    assert!(
        check(Comparison {
            constants: std::cmp::Ordering::Greater,
            ..pair
        })
        .is_none()
    );
    assert!(
        check(Comparison {
            lhs: Ordering::Greater,
            rhs: Ordering::Less,
            constants: std::cmp::Ordering::Greater,
            ..pair
        })
        .is_some()
    );
}

use crate::{iterator_steps::control, manual_next_back};

#[test]
fn reversed_range_next_is_selected() {
    control(
        manual_next_back::lower,
        "fn f() { let _ = (0..8).rev().next(); }",
        Some(".rev().next()"),
    );
}

#[test]
fn ordinary_next_is_left_alone() {
    control(
        manual_next_back::lower,
        "fn f() { let _ = (0..8).next(); }",
        None,
    );
}

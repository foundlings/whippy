use crate::{double_ended_iterator_last, iterator_steps::control};

#[test]
fn slice_iterator_last_is_selected() {
    control(
        double_ended_iterator_last::lower,
        "fn f(values: [u8; 2]) { let _ = values.iter().last(); }",
        Some("values.iter().last()"),
    );
}

#[test]
fn bounded_range_last_is_selected() {
    control(
        double_ended_iterator_last::lower,
        "fn f() { let _ = (0..8).last(); }",
        Some("(0..8).last()"),
    );
}

#[test]
fn custom_last_is_left_alone() {
    control(
        double_ended_iterator_last::lower,
        "struct X; impl X { fn last(&self) {} } fn f(x: X) { x.last(); }",
        None,
    );
}

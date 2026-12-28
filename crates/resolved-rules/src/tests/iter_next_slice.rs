use crate::{iter_next_slice, iterator_steps::control};

#[test]
fn array_iterator_next_is_selected() {
    control(
        iter_next_slice::lower,
        "fn f(values: [u8; 2]) { let _ = values.iter().next(); }",
        Some("values.iter().next()"),
    );
}

#[test]
fn option_iterator_next_is_left_for_worker_type_evidence() {
    control(
        iter_next_slice::lower,
        "fn f(value: Option<u8>) { let _ = value.iter().next(); }",
        Some("value.iter().next()"),
    );
}

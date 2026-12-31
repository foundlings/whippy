use crate::{iterator_map_site::method_control, manual_inspect};

#[test]
fn mapping_back_to_input() {
    method_control(
        manual_inspect::lower,
        "values.iter().map(|value| { observe(value); value })",
        Some("map"),
    );
    method_control(
        manual_inspect::lower,
        "values.iter().map(|value| value + 1)",
        None,
    );
    method_control(
        manual_inspect::lower,
        "Err(0).map_err(|error| { observe(error); error })",
        Some("map_err"),
    );
}

#[test]
fn selects_identity_callbacks_with_panic_returns_and_cell_updates() {
    method_control(
        manual_inspect::lower,
        "Some(0).map(|value| { if value == 0 { panic!(); } value })",
        Some("map"),
    );
    method_control(
        manual_inspect::lower,
        "Some(String::new()).map(|value| { if value.is_empty() { let _ = || { let _ = &value; }; return value; } value })",
        Some("map"),
    );
    method_control(
        manual_inspect::lower,
        "Some(Cell::new(0)).map(|value| { value.set(1); value })",
        Some("map"),
    );
}

#[test]
fn rejects_nonidentity_tails() {
    method_control(
        manual_inspect::lower,
        "Some(0).map(|value| { if value == 0 { return value + 1; } value })",
        None,
    );
}

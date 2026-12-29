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

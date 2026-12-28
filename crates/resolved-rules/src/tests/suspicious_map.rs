use crate::{iterator_map_site::method_control, suspicious_map};

#[test]
fn count_after_map() {
    method_control(
        suspicious_map::lower,
        "values.iter().map(|value| value + 1).count()",
        Some("values"),
    );
    method_control(
        suspicious_map::lower,
        "values.iter().filter(|value| **value > 0).count()",
        None,
    );
}

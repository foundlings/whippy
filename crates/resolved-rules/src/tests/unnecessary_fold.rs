use crate::{iterator_map_site::method_control, unnecessary_fold};

#[test]
fn additive_fold() {
    method_control(
        unnecessary_fold::lower,
        "values.iter().fold(0, |total, item| total + item)",
        Some("fold"),
    );
    method_control(
        unnecessary_fold::lower,
        "values.iter().fold(0, |total, item| total - item)",
        None,
    );
}

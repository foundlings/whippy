use crate::{iterator_map_site::method_control, result_filter_map};

#[test]
fn direct_result_pair() {
    method_control(
        result_filter_map::lower,
        "values.filter(|result| result.is_ok()).map(|result| result.unwrap())",
        Some("filter"),
    );
    method_control(
        result_filter_map::lower,
        "values.filter(|result| result.is_err()).map(|result| result.unwrap_err())",
        None,
    );
}

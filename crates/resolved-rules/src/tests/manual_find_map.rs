use crate::{iterator_map_site::method_control, manual_find_map};

#[test]
fn find_then_unwrap() {
    method_control(
        manual_find_map::lower,
        "values.find(|item| item.is_some()).map(|item| item.unwrap())",
        Some("find"),
    );
    method_control(
        manual_find_map::lower,
        "values.find(|item| item.is_some()).map(|item| item)",
        None,
    );
}

use crate::{iterator_map_site::method_control, search_is_some};

#[test]
fn iterator_find_is_some() {
    method_control(
        search_is_some::lower,
        "values.find(|item| *item > 0).is_some()",
        Some("find"),
    );
    method_control(search_is_some::lower, "values.next().is_some()", None);
}

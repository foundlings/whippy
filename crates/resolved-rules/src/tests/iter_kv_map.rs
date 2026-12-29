use crate::{iter_kv_map, iterator_map_site::method_control};

#[test]
fn map_value_projection() {
    method_control(
        iter_kv_map::lower,
        "map.iter().map(|(_, value)| value)",
        Some("map.iter().map"),
    );
    method_control(
        iter_kv_map::lower,
        "map.iter().map(|(key, value)| (key, value))",
        None,
    );
}

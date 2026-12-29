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
    method_control(
        iter_kv_map::lower,
        "map.clone().into_iter().map(|(key, _)| key)",
        Some("map.clone().into_iter().map"),
    );
    method_control(
        iter_kv_map::lower,
        "map.iter().flat_map(|(_key, value)| value)",
        Some("map.iter().flat_map"),
    );
    method_control(
        iter_kv_map::lower,
        "map.clone().into_iter().filter_map(|(_, value)| Some(value))",
        Some("map.clone().into_iter().filter_map"),
    );
    method_control(
        iter_kv_map::lower,
        "map.iter().map(callback)",
        None,
    );
    method_control(
        iter_kv_map::lower,
        "map.iter().map(|(key, value, extra)| key)",
        None,
    );
}

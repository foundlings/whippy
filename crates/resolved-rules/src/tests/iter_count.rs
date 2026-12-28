use crate::{iter_count, iterator_map_site::method_control};

#[test]
fn standard_collection_count() {
    method_control(
        iter_count::lower,
        "values.iter().count()",
        Some("values.iter().count()"),
    );
    method_control(
        iter_count::lower,
        "custom.iter().count()",
        Some("custom.iter().count()"),
    );
}

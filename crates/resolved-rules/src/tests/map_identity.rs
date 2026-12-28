use crate::{iterator_map_site::method_control, map_identity};

#[test]
fn identity_closure() {
    method_control(
        map_identity::lower,
        "values.map(|item| item)",
        Some(".map(|item| item)"),
    );
    method_control(map_identity::lower, "values.map(|item| item + 1)", None);
}

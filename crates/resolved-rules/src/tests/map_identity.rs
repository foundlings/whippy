use crate::{iterator_map_site::method_control, map_identity};

#[test]
fn identity_closure() {
    method_control(
        map_identity::lower,
        "values.map(|item| item)",
        Some(".map(|item| item)"),
    );
    method_control(map_identity::lower, "values.map(|item| item + 1)", None);
    method_control(
        map_identity::lower,
        "value.map_err(|error| error)",
        Some(".map_err(|error| error)"),
    );
    method_control(
        map_identity::lower,
        "value.map_err(|error: u32| error)",
        None,
    );
}

#[test]
fn struct_reconstruction_closures() {
    method_control(
        map_identity::lower,
        "values.map(|Record { first, second }| Record { first, second })",
        Some(".map(|Record { first, second }| Record { first, second })"),
    );
    method_control(
        map_identity::lower,
        "values.map(|Pair(first, second)| Pair(first, second))",
        Some(".map(|Pair(first, second)| Pair(first, second))"),
    );
}

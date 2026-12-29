use crate::{inspect_for_each, iterator_map_site::method_control};

#[test]
fn inspect_before_consuming() {
    method_control(
        inspect_for_each::lower,
        "values.iter().inspect(|_| {}).for_each(|_| {})",
        Some("inspect"),
    );
    method_control(
        inspect_for_each::lower,
        "values.iter().for_each(|_| {})",
        None,
    );
}

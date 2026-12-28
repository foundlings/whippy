use crate::{iter_overeager_cloned, iterator_map_site::method_control};

#[test]
fn clone_after_limit() {
    method_control(
        iter_overeager_cloned::lower,
        "values.iter().cloned().take(1)",
        Some("values.iter().cloned().take(1)"),
    );
    method_control(
        iter_overeager_cloned::lower,
        "values.iter().take(1).cloned()",
        None,
    );
}

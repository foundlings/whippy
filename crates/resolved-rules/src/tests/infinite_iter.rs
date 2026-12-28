use crate::{infinite_iter, iterator_map_site::method_control};

#[test]
fn standard_repeat_count() {
    method_control(
        infinite_iter::lower,
        "std::iter::repeat(1).count()",
        Some("std::iter"),
    );
    method_control(
        infinite_iter::lower,
        "std::iter::repeat(1).take(2).count()",
        None,
    );
}

use crate::{iter_out_of_bounds, iterator_map_site::method_control};

#[test]
fn literal_array_skip() {
    method_control(
        iter_out_of_bounds::lower,
        "[1, 2].iter().skip(3)",
        Some("[1, 2].iter().skip(3)"),
    );
    method_control(iter_out_of_bounds::lower, "[1, 2].iter().skip(2)", None);
}

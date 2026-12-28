use crate::{iterator_map_site::method_control, lines_filter_map_ok};

#[test]
fn direct_adapters() {
    method_control(
        lines_filter_map_ok::lower,
        "reader.lines().filter_map(Result::ok)",
        Some("filter_map"),
    );
    method_control(
        lines_filter_map_ok::lower,
        "reader.lines().flat_map(Result::ok)",
        Some("flat_map"),
    );
    method_control(
        lines_filter_map_ok::lower,
        "reader.lines().flatten()",
        Some("flatten"),
    );
    method_control(
        lines_filter_map_ok::lower,
        "values.filter_map(Result::ok)",
        Some("filter_map"),
    );
}

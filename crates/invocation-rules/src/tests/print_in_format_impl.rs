use crate::{print_in_format_impl::LINT, written};

#[test]
fn requires_a_standard_print_name_in_a_format_trait_method() {
    let count = |text| {
        written(text)
            .and_then(|invocation| invocation.written)
            .map_or(0, |call| {
                call.checks
                    .iter()
                    .filter(|check| check.lint.name == LINT.name)
                    .count()
            })
    };
    assert_eq!(
        count(
            "impl std::fmt::Display for Item { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { println!(\"item\"); Ok(()) } }"
        ),
        1
    );
    assert_eq!(count("fn print_item() { println!(\"item\"); }"), 0);
    assert_eq!(
        count("trait Display { fn fmt(&self) { println!(\"item\"); } }"),
        0
    );
}

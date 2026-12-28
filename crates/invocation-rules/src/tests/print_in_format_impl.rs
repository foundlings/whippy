use crate::{print_in_format_impl::LINT, written_source};

#[test]
fn requires_a_standard_print_name_in_a_format_trait_method() {
    let count = |text| {
        written_source(text)
            .iter()
            .flat_map(|invocation| invocation.written.iter())
            .flat_map(|call| &call.checks)
            .filter(|check| check.lint.name == LINT.name)
            .count()
    };
    assert_eq!(
        count(
            "struct Item; impl std::fmt::Display for Item { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { println!(\"item\"); Ok(()) } }"
        ),
        1
    );
    assert_eq!(count("fn print_item() { println!(\"item\"); }"), 0);
    assert_eq!(
        count("trait Display { fn fmt(&self) { println!(\"item\"); } }"),
        0
    );
}

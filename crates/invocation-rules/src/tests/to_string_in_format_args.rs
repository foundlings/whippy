use crate::{to_string_in_format_args::LINT, written_source};

#[test]
fn asks_only_for_plain_formatting_of_to_string_calls() {
    let checks = |text| {
        written_source(text)
            .iter()
            .flat_map(|invocation| invocation.written.iter())
            .flat_map(|call| &call.checks)
            .filter(|check| check.lint.name == LINT.name)
            .map(|check| check.evidence.is_some())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        checks("fn show(value: Item) { println!(\"{}\", value.to_string()); }"),
        vec![true]
    );
    assert_eq!(
        checks("fn show(value: Item) { println!(\"{:?}\", value.to_string()); }"),
        vec![]
    );
    assert_eq!(
        checks("fn show(value: Item) { println!(\"{value}\", value = value.to_string()); }"),
        vec![true]
    );
}

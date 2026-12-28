use crate::{to_string_in_format_args::LINT, written};

#[test]
fn asks_only_for_plain_formatting_of_to_string_calls() {
    let checks = |text| {
        written(text)
            .and_then(|invocation| invocation.written)
            .map(|call| {
                call.checks
                    .iter()
                    .filter(|check| check.lint.name == LINT.name)
                    .map(|check| check.evidence.is_some())
                    .collect::<Vec<_>>()
            })
    };
    assert_eq!(
        checks(r#"println!("{}", value.to_string())"#),
        Some(vec![true])
    );
    assert_eq!(
        checks(r#"println!("{:?}", value.to_string())"#),
        Some(vec![])
    );
    assert_eq!(
        checks(r#"println!("{value}", value = value.to_string())"#),
        Some(vec![])
    );
    assert_eq!(
        checks(r#"println!("{}", value.to_string())"#),
        Some(vec![true])
    );
}

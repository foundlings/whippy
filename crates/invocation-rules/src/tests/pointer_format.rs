use crate::{pointer_format::LINT, written};

#[test]
fn pointer_placeholders_are_checked_only_in_formatting_macros() {
    let findings = |text| {
        written(text)
            .into_iter()
            .flat_map(|invocation| invocation.written)
            .flat_map(|call| call.checks)
            .filter(|check| check.lint.name == LINT.name)
            .count()
    };
    assert_eq!(findings(r#"println!("{value:p}")"#), 1);
    assert_eq!(findings(r#"println!("{{value:p}}")"#), 0);
    assert_eq!(findings(r#"other!("{value:p}")"#), 0);
    assert_eq!(findings(r#"println!("{value:?}")"#), 1);
    assert_eq!(findings(r#"println!("{value}")"#), 0);
}

use crate::{useless_format::LINT, written};

#[test]
fn plain_format_requires_no_template_text_with_an_operand() {
    let count = |text| {
        written(text)
            .and_then(|invocation| invocation.written)
            .map_or(0, |call| {
                call.checks
                    .into_iter()
                    .filter(|check| check.lint.name == LINT.name)
                    .count()
            })
    };
    assert_eq!(count(r#"format!("{{moss}}")"#), 1);
    assert_eq!(count(r#"format!("{text}")"#), 2);
    assert_eq!(count(r#"format!("{{}}{text}")"#), 0);
    assert_eq!(count(r#"format!("{text:?}")"#), 0);
}

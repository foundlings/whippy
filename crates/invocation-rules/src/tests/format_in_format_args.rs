use crate::{format_in_format_args::LINT, written};

#[test]
fn excluded_when_nested_result_is_reused_or_formatted() {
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
    assert_eq!(count(r#"println!("{{}} {}", format!("count={n}"))"#), 1);
    assert_eq!(count(r#"println!("{0} {0}", format!("count={n}"))"#), 0);
    assert_eq!(count(r#"println!("{:>8}", format!("count={n}"))"#), 0);
    assert_eq!(count(r#"println!("{}", format_args!("count={n}"))"#), 0);
}

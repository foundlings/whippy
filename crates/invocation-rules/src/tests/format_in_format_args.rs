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

#[test]
fn marked_same_file_formatting_wrapper_is_a_candidate() {
    let source = r#"
#[clippy::format_args]
macro_rules! conditional_output {
    ($enabled:expr, $($arguments:tt)*) => {{
        if $enabled { println!($($arguments)*) }
    }};
}
fn report() {
    conditional_output!(true, "{}", format!("value={}", 3));
}
"#;
    let count = crate::written_source(source)
        .into_iter()
        .filter_map(|invocation| invocation.written)
        .flat_map(|written| written.checks)
        .filter(|check| check.lint.name == LINT.name)
        .count();
    assert_eq!(count, 1);
}

#[test]
fn wrapper_controls_require_the_marker_and_forwarded_print_arguments() {
    let source = r#"
macro_rules! unmarked_output {
    ($enabled:expr, $($arguments:tt)*) => {{ if $enabled { println!($($arguments)*) } }};
}
#[clippy::format_args]
macro_rules! non_forwarding_output {
    ($enabled:expr, $($arguments:tt)*) => {{ if $enabled { println!("constant") } }};
}
fn report() {
    unmarked_output!(true, "{}", format!("value={}", 3));
    non_forwarding_output!(true, "{}", format!("value={}", 3));
}
"#;
    let count = crate::written_source(source)
        .into_iter()
        .filter_map(|invocation| invocation.written)
        .flat_map(|written| written.checks)
        .filter(|check| check.lint.name == LINT.name)
        .count();
    assert_eq!(count, 0);
}

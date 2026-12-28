use crate::{uninlined_format_args::LINT, written};

#[test]
fn reports_only_simple_named_arguments() {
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
    assert_eq!(count("println!(\"{value}\", value = value)"), 1);
    assert_eq!(count("println!(\"{value}\", value = other)"), 0);
    assert_eq!(count("println!(\"{}\", value)"), 1);
    assert_eq!(count("println!(\"{}\", 1)"), 0);
}

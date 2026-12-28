use crate::{uninlined_format_args::LINT, written};

#[test]
fn reports_only_rewritable_referenced_arguments() {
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
    assert_eq!(count("println!(\"{value}\", value = other)"), 1);
    assert_eq!(count("println!(\"{value}\", value = other + 1)"), 0);
    assert_eq!(count("println!(\"{}\", value)"), 1);
    assert_eq!(count("println!(\"{}\", 1)"), 0);
    assert_eq!(
        count("println!(\"{value:width$}\", value = value, width = width)"),
        1
    );
    assert_eq!(count("println!(\"{} {1}\", value, 2)"), 0);
}

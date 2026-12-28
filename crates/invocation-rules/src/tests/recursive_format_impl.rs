use crate::{recursive_format_impl::LINT, written};

#[test]
fn requires_display_fmt_and_a_standard_self_to_string_call() {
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
            "impl std::fmt::Display for Item { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { println!(\"{}\", self.to_string()); Ok(()) } }"
        ),
        1
    );
    assert_eq!(
        count(
            "impl std::fmt::Debug for Item { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { println!(\"{}\", self.to_string()); Ok(()) } }"
        ),
        0
    );
    assert_eq!(
        count("fn fmt(&self) { println!(\"{}\", self.to_string()); }"),
        0
    );
}

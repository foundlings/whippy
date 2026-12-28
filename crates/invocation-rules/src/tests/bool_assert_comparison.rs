use crate::{bool_assert_comparison::LINT, written};

#[test]
fn asks_about_only_the_nonliteral_operand() {
    let primary = |text| {
        written(text)
            .and_then(|invocation| invocation.written)
            .and_then(|call| {
                call.checks
                    .into_iter()
                    .find(|check| check.lint.name == LINT.name)
                    .and_then(|check| check.evidence)
            })
    };
    let text = "debug_assert_ne!(ready(), false)";
    assert!(primary(text).is_some_and(|ask| {
        let start = usize::try_from(ask.span.start).ok();
        let end = usize::try_from(ask.span.end).ok();
        start.zip(end).and_then(|(start, end)| text.get(start..end)) == Some("ready()")
    }));
    assert!(primary("assert_eq!(true, false)").is_none());
    assert!(primary("assert_ne!(left, right)").is_none());
}

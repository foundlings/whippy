use crate::{assertions_on_constants::LINT, written};

#[test]
fn distinguishes_literal_and_semantic_assertions() {
    let shape = |text| {
        written(text)
            .and_then(|invocation| invocation.written)
            .and_then(|call| {
                call.checks
                    .into_iter()
                    .find(|check| check.lint.name == LINT.name)
                    .map(|check| check.evidence.is_some())
            })
    };
    assert_eq!(shape("assert!(true)"), Some(false));
    assert_eq!(shape("assert!(READY)"), Some(true));
    assert_eq!(shape("debug_assert!(false)"), None);
    assert_eq!(shape("assert!(check())"), None);
}

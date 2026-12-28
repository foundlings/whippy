use crate::{useless_concat::LINT, written};

#[test]
fn requires_the_parenthesized_unqualified_spelling_and_zero_or_one_literal() {
    let hit = |text| {
        written(text)
            .and_then(|invocation| invocation.written)
            .is_some_and(|call| call.checks.iter().any(|check| check.lint.name == LINT.name))
    };
    assert!(hit("concat!()"));
    assert!(hit("concat!(true,)"));
    assert!(hit("concat!(-7)"));
    assert!(!hit("concat!(true, false)"));
    assert!(!hit("concat![true]"));
    assert!(!hit("std::concat!(true)"));
}

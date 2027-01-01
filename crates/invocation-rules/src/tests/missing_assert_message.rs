use crate::{
    Target,
    missing_assert_message::{LINT, check},
    written,
};
use whippy_evidence::Origin;

fn reports(source: &str, path: &str) -> bool {
    written(source).is_some_and(|invocation| {
        check(&invocation, Origin::Builtin, path, Target::Normal).is_some()
    })
}

#[test]
fn reports_all_six_standard_assertion_macros_without_messages() {
    for (source, path) in [
        ("assert!(condition)", "core::assert"),
        ("assert_eq!(left, right)", "core::assert_eq"),
        ("assert_ne!(left, right,)", "core::assert_ne"),
        ("debug_assert!(condition,)", "core::debug_assert"),
        ("debug_assert_eq!(left, right)", "core::debug_assert_eq"),
        ("debug_assert_ne!(left, right,)", "core::debug_assert_ne"),
    ] {
        let invocation = written(source);
        assert!(invocation.is_some_and(|invocation| {
            check(&invocation, Origin::Builtin, path, Target::Normal)
                .is_some_and(|candidate| candidate.lint.name == LINT.name)
        }));
    }
}

#[test]
fn ignores_custom_messages_nonstandard_macros_and_test_targets() {
    for (source, path) in [
        ("assert!(condition, \"details\")", "core::assert"),
        ("assert_eq!(left, right, \"details\")", "core::assert_eq"),
        ("assert_ne!(left, right, \"details\")", "core::assert_ne"),
        (
            "debug_assert!(condition, \"details\")",
            "core::debug_assert",
        ),
        (
            "debug_assert_eq!(left, right, \"details\")",
            "core::debug_assert_eq",
        ),
        (
            "debug_assert_ne!(left, right, \"details\")",
            "core::debug_assert_ne",
        ),
    ] {
        assert!(!reports(source, path));
    }
    let invocation = written("assert!(condition)");
    assert!(invocation.is_some_and(|invocation| {
        check(&invocation, Origin::Builtin, "core::assert", Target::Test).is_none()
            && check(
                &invocation,
                Origin::Dependency,
                "core::assert",
                Target::Normal,
            )
            .is_none()
            && check(
                &invocation,
                Origin::Builtin,
                "project::assert",
                Target::Normal,
            )
            .is_none()
    }));
}

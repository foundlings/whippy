use crate::{manual_assert_eq::LINT, written};
use whippy_evidence::{MacroOperand, Want};

fn ask(source: &str) -> Option<whippy_evidence::Ask> {
    written(source)
        .and_then(|invocation| invocation.written)
        .and_then(|call| {
            call.checks
                .into_iter()
                .find(|check| check.lint.name == LINT.name)
                .and_then(|check| check.evidence)
        })
}

#[test]
fn asks_for_written_standard_equality_comparisons_without_messages() {
    for source in [
        "assert!(left == right)",
        "assert!(left != right)",
        "debug_assert!(left == right)",
        "debug_assert!(left != right)",
    ] {
        assert!(ask(source).is_some_and(|question| {
            question.want == Want::MacroOperand(MacroOperand::AssertionComparison)
        }));
    }
    assert!(ask("assert!(left > right)").is_none());
    assert!(ask("assert!(left == right, \"details\")").is_none());
}

#[test]
fn supplies_the_two_machine_edit_parts_for_both_operators() {
    for (source, suffix) in [
        ("assert!(left == right)", "_eq"),
        ("debug_assert!(left != right)", "_ne"),
    ] {
        let invocation = written(source);
        assert!(invocation.is_some());
        if let Some(invocation) = invocation {
            let edits = invocation.manual_assert_edits(invocation.range);
            assert!(edits.is_some());
            if let Some(edits) = edits {
                for (edit, expected) in edits.changes.into_iter().zip([suffix, ", "]) {
                    assert_eq!(edit.replacement, expected);
                }
            }
        }
    }
}

#[test]
fn excludes_assertions_inside_macro_definitions_and_invocations() {
    let calls = crate::written_source(
        "macro_rules! custom { () => { assert!(1 == 1); } }\nfn check() { custom!(); }",
    );
    assert!(calls.into_iter().all(|invocation| {
        invocation.written.is_none_or(|call| {
            call.checks
                .iter()
                .all(|check| check.lint.name != LINT.name)
        })
    }));
}

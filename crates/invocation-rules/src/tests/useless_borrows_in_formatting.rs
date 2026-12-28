use crate::{useless_borrows_in_formatting::LINT, written};
use whippy_evidence::{FormattingTrait, Want};

#[test]
fn asks_only_for_borrows_used_by_display_or_debug_placeholders() {
    let checks = |text| {
        written(text)
            .and_then(|invocation| invocation.written)
            .map(|call| {
                call.checks
                    .iter()
                    .filter(|check| check.lint.name == LINT.name)
                    .filter_map(|check| check.evidence.map(|ask| ask.want))
                    .collect::<Vec<Want>>()
            })
    };
    assert_eq!(
        checks("println!(\"{}\", &value)"),
        Some(vec![Want::FormattingBorrow(FormattingTrait::Display)])
    );
    assert_eq!(
        checks("println!(\"{:?}\", &value)"),
        Some(vec![Want::FormattingBorrow(FormattingTrait::Debug)])
    );
    assert_eq!(checks("println!(\"{:x}\", &value)"), Some(vec![]));
    assert_eq!(checks("println!(\"{}\", value)"), Some(vec![]));
}

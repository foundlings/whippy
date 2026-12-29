use crate::{useless_borrows_in_formatting::LINT, written_source};
use whippy_evidence::{FormattingTrait, Want};

#[test]
fn asks_only_for_borrows_used_by_display_or_debug_placeholders() {
    let checks = |text| {
        written_source(text)
            .iter()
            .flat_map(|invocation| invocation.written.iter())
            .flat_map(|call| &call.checks)
            .filter(|check| check.lint.name == LINT.name)
            .filter_map(|check| check.evidence.map(|ask| ask.want))
            .collect::<Vec<Want>>()
    };
    assert_eq!(
        checks("fn show(value: i32) { println!(\"{}\", &value); }"),
        vec![Want::FormattingBorrow(FormattingTrait::Display)]
    );
    assert_eq!(
        checks("fn show(value: i32) { println!(\"{:?}\", &value); }"),
        vec![Want::FormattingBorrow(FormattingTrait::Debug)]
    );
    assert_eq!(
        checks("fn show(value: i32) { println!(\"{:x}\", &value); }"),
        vec![]
    );
    assert_eq!(
        checks("fn show(value: i32) { println!(\"{}\", value); }"),
        vec![]
    );
}

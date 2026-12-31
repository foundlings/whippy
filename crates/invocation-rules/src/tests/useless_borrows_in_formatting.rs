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

#[test]
fn asks_for_written_dynamic_width_and_precision_borrows() {
    let source = "fn show(value: usize, width: usize, precision: usize) {\n\
        println!(\"{0:1$.2$}\", &value, &width, &precision);\n\
        println!(\"{0:1$.2$?}\", &value, &width, &precision);\n\
        println!(\"{:.*}\", &precision, &value);\n\
    }";
    let observed = written_source(source)
        .iter()
        .flat_map(|invocation| invocation.written.iter())
        .flat_map(|call| &call.checks)
        .filter(|check| check.lint.name == LINT.name)
        .filter_map(|check| {
            let ask = check.evidence?;
            let Want::FormattingBorrow(formatting) = ask.want else {
                return None;
            };
            let start = usize::try_from(ask.span.start).ok()?;
            let end = usize::try_from(ask.span.end).ok()?;
            Some((formatting, source.get(start..end)?.to_owned()))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        observed,
        vec![
            (FormattingTrait::Display, "&value".to_owned()),
            (FormattingTrait::Display, "&width".to_owned()),
            (FormattingTrait::Display, "&precision".to_owned()),
            (FormattingTrait::Debug, "&value".to_owned()),
            (FormattingTrait::Debug, "&width".to_owned()),
            (FormattingTrait::Debug, "&precision".to_owned()),
            (FormattingTrait::Display, "&value".to_owned()),
            (FormattingTrait::Display, "&precision".to_owned()),
        ]
    );
}

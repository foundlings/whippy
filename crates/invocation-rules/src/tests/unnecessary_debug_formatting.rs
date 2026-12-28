use crate::{unnecessary_debug_formatting::LINT, written};
use whippy_evidence::{FormatCapture, MacroOperand, Want};

#[test]
fn debug_questions_point_at_the_operand_and_exclude_display() {
    let questions = |text| {
        written(text)
            .into_iter()
            .flat_map(|invocation| invocation.written)
            .flat_map(|call| call.checks)
            .filter(|check| check.lint.name == LINT.name)
            .filter_map(|check| check.evidence)
            .map(|ask| (ask.span.start, ask.span.end, ask.want))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        questions(r#"println!("{path:?}")"#),
        [(11, 15, Want::FormatCapture(FormatCapture::DebugDisplay))]
    );
    assert_eq!(
        questions(r#"format!("{:#?}", data)"#),
        [(
            17,
            21,
            Want::MacroOperand(MacroOperand::Type(FormatCapture::DebugDisplay))
        )]
    );
    assert!(questions(r#"println!("{path}")"#).is_empty());
    assert!(questions(r#"other!("{path:?}")"#).is_empty());
    assert!(questions(r#"anyhow!("{:?}", value)"#).is_empty());
}

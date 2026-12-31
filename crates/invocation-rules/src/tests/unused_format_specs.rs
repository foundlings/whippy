use crate::{unused_format_specs::LINT, written};
use whippy_evidence::{FormatCapture, MacroOperand, Want};

#[test]
fn distinguishes_literal_width_and_other_options() {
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
    assert_eq!(shape(r#"println!("{:#03X}", 1)"#), Some(false));
    assert_eq!(shape(r#"println!("{:#04X}", 1)"#), Some(true));
    assert_eq!(shape(r#"println!("{:.*}", 2, args)"#), Some(true));
    assert_eq!(shape(r#"println!("{:?}", args)"#), None);
    assert_eq!(shape(r#"println!("{:x?}", args)"#), Some(true));
}


#[test]
fn marked_wrapper_checks_explicit_and_named_arguments() {
    let source = r#"
#[clippy::format_args]
macro_rules! write_when {
    ($enabled:expr, $($pieces:tt)*) => {{
        if $enabled { println!($($pieces)*) }
    }};
}
fn report() {
    write_when!(true, "{:3}", format_args!("ready"));
    write_when!(true, "{:.2}", format_args!("ready"));
    let args = format_args!("constant");
    write_when!(true, "{args:3}");
}
"#;
    let questions = crate::written_source(source)
        .into_iter()
        .filter_map(|invocation| invocation.written)
        .flat_map(|call| call.checks)
        .filter(|check| check.lint.name == LINT.name)
        .filter_map(|check| check.evidence)
        .map(|ask| ask.want)
        .collect::<Vec<_>>();

    assert_eq!(
        questions,
        [
            Want::MacroOperand(MacroOperand::Type(FormatCapture::Arguments)),
            Want::MacroOperand(MacroOperand::Type(FormatCapture::Arguments)),
            Want::FormatCapture(FormatCapture::Arguments),
        ]
    );
}

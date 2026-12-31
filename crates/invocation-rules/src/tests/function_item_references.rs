use crate::{function_item_references::LINT, written_source};
use whippy_evidence::{FormatCapture, MacroOperand, Want};

#[test]
fn collects_pointer_formatted_arguments_for_semantic_filtering() {
    let source = r#"
fn value() {}
struct Local;
impl Local { fn value() {} }
fn use_it() {
    println!("{:p}", &value);
    print!("{:p}", &Local::value);
    let _ = format!("{:p}", &mut value);
    let item = value;
    let _ = format!("{:p}", &item);
    let reference = &value;
    println!("{reference:p}");
    println!("{:p}", reference);
    println!("{slot:p}", slot = &value);
    println!("{:p}", value as fn());
    let pointer: fn() = value;
    println!("{:p}", &pointer);
    println!("{:p}", &7_i32);
    let _ = &value;
}
"#;
    let checks = written_source(source)
        .into_iter()
        .filter_map(|invocation| invocation.written)
        .flat_map(|call| call.checks)
        .filter(|check| check.lint.name == LINT.name)
        .collect::<Vec<_>>();
    assert_eq!(checks.len(), 10);
    assert_eq!(
        checks
            .iter()
            .filter_map(|check| check.evidence.map(|ask| ask.want))
            .collect::<Vec<_>>(),
        [
            Want::MacroOperand(MacroOperand::Type(FormatCapture::FunctionItemReference)),
            Want::MacroOperand(MacroOperand::Type(FormatCapture::FunctionItemReference)),
            Want::MacroOperand(MacroOperand::Type(FormatCapture::FunctionItemReference)),
            Want::MacroOperand(MacroOperand::Type(FormatCapture::FunctionItemReference)),
            Want::FormatCapture(FormatCapture::FunctionItemReference),
            Want::MacroOperand(MacroOperand::Type(FormatCapture::FunctionItemReference)),
            Want::MacroOperand(MacroOperand::Type(FormatCapture::FunctionItemReference)),
            Want::MacroOperand(MacroOperand::Type(FormatCapture::FunctionItemReference)),
            Want::MacroOperand(MacroOperand::Type(FormatCapture::FunctionItemReference)),
            Want::MacroOperand(MacroOperand::Type(FormatCapture::FunctionItemReference)),
        ]
    );
}

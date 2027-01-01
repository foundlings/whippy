use super::Operation;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

fn reports(source: &str, left_type: Type, right_type: Type) -> Result<bool, String> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let operation = tree
        .syntax()
        .descendants()
        .find_map(|node| Operation::lower(&node))
        .ok_or_else(|| "no operation site".to_owned())?;
    let [left, right] = operation.asks();
    let facts = [
        Fact {
            ask: left,
            provenance: Provenance::Source,
            answer: Answer::Type(left_type),
        },
        Fact {
            ask: right,
            provenance: Provenance::Source,
            answer: Answer::Type(right_type),
        },
    ]
    .into_iter()
    .collect::<Facts>();
    Ok(operation.check(&facts).is_some())
}

#[test]
fn reports_integer_binary_and_assignment_operations_with_references() -> Result<(), String> {
    let integer = Type::Integer("i32".into());
    assert!(reports(
        "fn f() { let _ = a / b; }",
        integer.clone(),
        integer.clone()
    )?);
    assert!(reports(
        "fn f() { let _ = a % b; }",
        integer.clone(),
        integer.clone()
    )?);
    assert!(reports(
        "fn f() { a /= b; }",
        integer.clone(),
        integer.clone()
    )?);
    assert!(reports(
        "fn f() { a %= b; }",
        integer.clone(),
        integer.clone()
    )?);
    assert!(reports(
        "fn f() { let _ = a / b; }",
        Type::Reference(Box::new(integer.clone())),
        Type::Reference(Box::new(integer)),
    )?);
    Ok(())
}

#[test]
fn excludes_float_and_custom_operator_evidence() -> Result<(), String> {
    assert!(!reports(
        "fn f() { let _ = a / b; }",
        Type::Float("f64".into()),
        Type::Float("f64".into()),
    )?);
    assert!(!reports(
        "fn f() { let _ = a / b; }",
        Type::Integer("i32".into()),
        Type::Other,
    )?);
    Ok(())
}

#[test]
fn skips_macro_definition_operators() -> Result<(), String> {
    let tree = SourceFile::parse(
        "macro_rules! divide { () => { left / right }; }",
        Edition::Edition2024,
    )
    .tree();
    let operation = tree
        .syntax()
        .descendants()
        .find_map(|node| Operation::lower(&node));
    assert!(operation.is_none());
    Ok(())
}

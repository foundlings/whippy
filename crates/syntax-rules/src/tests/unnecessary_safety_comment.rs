use super::{SafetyCommentSite, check};
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_safe_items_and_statements_with_preceding_safety_comments()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
// SAFETY:
const VALUE: u32 = 0;
// SAFETY:
static STATIC: u32 = 0;
// SAFETY:
struct Record;
// SAFETY:
enum Empty {}
// SAFETY:
mod nested {}
fn inspect() -> u32 {
    // SAFETY: this is safe
    let number = 42;
    // SAFETY: this is safe
    if number > 24 {}
    // SAFETY: this is safe
    24
}
fn attributed() -> i32 {
    // SAFETY: return does not need an unsafe justification
    #[must_use]
    return 33;
}
fn negative(pointer: *const u8) {
    // ordinary comment
    let number = 1;
    // SAFETY: pointer is valid
    let _ = unsafe { *pointer };
    let _ = number;
}
#[allow(clippy::unnecessary_safety_comment)]
fn allowed() {
    // SAFETY: explicitly allowed
    let number = 2;
    let _ = number;
}
"#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let findings = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| SafetyCommentSite::lower(&node, source))
        .map(check)
        .collect::<Vec<_>>();
    // Lint levels are applied during emission, after syntax collection.
    assert_eq!(findings.len(), 10);
    let messages = findings
        .iter()
        .map(|finding| finding.message)
        .collect::<Vec<_>>();
    assert_eq!(
        messages
            .iter()
            .filter(|message| **message == "constant has unnecessary safety comment")
            .count(),
        1
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| **message == "static has unnecessary safety comment")
            .count(),
        1
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| **message == "struct has unnecessary safety comment")
            .count(),
        1
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| **message == "enum has unnecessary safety comment")
            .count(),
        1
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| **message == "module has unnecessary safety comment")
            .count(),
        1
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| **message == "statement has unnecessary safety comment")
            .count(),
        4
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| **message == "expression has unnecessary safety comment")
            .count(),
        1
    );
    let item = findings
        .iter()
        .find(|finding| finding.message == "constant has unnecessary safety comment")
        .ok_or("constant finding")?;
    assert_eq!(
        source.get(std::ops::Range::<usize>::from(item.range)),
        Some("const VALUE: u32 = 0;")
    );
    Ok(())
}

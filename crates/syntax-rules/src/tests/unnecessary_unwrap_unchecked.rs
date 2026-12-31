use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowered(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| Site::lower(&node).is_some())
}

#[test]
fn recognizes_only_direct_unchecked_utf8_extraction() {
    assert!(lowered(
        "fn f(bytes: &[u8]) -> &str { unsafe { std::str::from_utf8(bytes).unwrap_unchecked() } }"
    ));
    assert!(!lowered(
        "fn f(bytes: &[u8]) -> &str { std::str::from_utf8(bytes).unwrap().as_ref() }"
    ));
    assert!(!lowered(
        "fn f(bytes: &[u8]) -> &str { unsafe { custom(bytes).unwrap_unchecked() } }"
    ));
}

#[test]
fn lowers_direct_inherent_calls() {
    assert!(lowered(
        "unsafe { value.read(input).unwrap_unchecked() }; unsafe { Value::make(input).unwrap_unchecked() }"
    ));
}

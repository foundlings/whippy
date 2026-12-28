use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn array_elements_with_suspicious_continuations() {
    let source =
        "fn f() { let _ = [\n  8 // trailing\n  -4,\n  6\n    *2,\n  4\n  &2,\n  3,\n  -1\n]; }";
    let mut findings = Vec::new();
    for node in SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
    {
        check(&node, source, &mut findings);
    }
    assert_eq!(findings.len(), 1);
}

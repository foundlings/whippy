use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_unparenthesized_shift_operands() {
    let parsed = SourceFile::parse(
        r#"fn check() {
        let _ = current << shift & mask >> shift;
        let _ = (current << shift) & mask;
        let _ = current << shift + 1;
        let _ = current & mask | backup;
        let _ = current & mask >> shift;
    }"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(
        spans,
        [
            "current << shift & mask >> shift",
            "current & mask >> shift"
        ]
    );
}

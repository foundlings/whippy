use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_arithmetic_and_typed_closure_precedence() {
    let parsed = SourceFile::parse(
        r#"fn check() {
        let _ = current + step << shift;
        let _ = current | step * 3;
        let _ = (current + step) << shift;
        let _ = current << 2 | step;
        let _ = || -> _ { current }.clone();
        let _ = || { current }.clone();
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
            "current + step << shift",
            "current | step * 3",
            "|| -> _ { current }.clone()"
        ]
    );
}

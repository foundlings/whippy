use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn spans_written_forms() {
    let parsed = SourceFile::parse(
        r#"fn f(a: bool, b: bool) -> bool {
    let _ = if a { (true) } else { false };
    let _ = if a { true } else { /* preserve */ false };
    let _ = if a { call(); true } else { false };
    let _ = if a { b } else { false };
    { if b { return true; } false }
}"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .filter_map(|branch| super::check(&branch))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(
        spans,
        [
            "if a { (true) } else { false }",
            "if b { return true; } false"
        ]
    );
}

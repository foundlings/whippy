use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn spans_written_forms() {
    let parsed = SourceFile::parse(
        r#"const C: u8 = if false { 1 } else { 0 };
fn f(a: bool) {
    let _ = if a { (0x01u8) } else { 0b0 };
    let _ = if a { 1 } else { 2 };
    let _ = if a { call(); 1 } else { 0 };
    let _ = if let true = a { 1 } else { 0 };
    let _ = [(); if true { 1 } else { 0 }];
    let _ = const { if true { 1 } else { 0 } };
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
    assert_eq!(spans, ["if a { (0x01u8) } else { 0b0 }"]);
}

use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn recognizes_plain_nested_exit_blocks_and_rejects_other_control_flow() {
    let parsed = SourceFile::parse(
        r#"fn f(a: bool, b: bool) {
    if a { { return; } } else { work(); }
    loop {
        if a { { break; } } else { work(); }
        if a { { continue; } } else { work(); }
    }
    if a { { work(); } } else { work(); }
    if a { { 'target: { break 'target; } } } else { work(); }
    if a { { async { return; }; } } else { work(); }
    if a { { let exit = || { return; }; exit(); } } else { work(); }
    if a { { const { 1 }; } } else { work(); }
    if a { { try { 1 }; } } else { work(); }
    let _ = if a { { return; } } else { work(); };
    if a { if b { return; } else { inner(); } } else { work(); }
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
            " else { work(); }",
            " else { work(); }",
            " else { work(); }",
            " else { inner(); }"
        ]
    );
}

#[test]
fn recognizes_written_panic_and_complete_exit_branches() {
    let parsed = SourceFile::parse(
        r#"fn work() {}
fn check(a: bool, b: bool, n: u8) {
    if a { panic!("direct"); } else { work(); }
    if a { { panic!("nested") } } else { work(); }
    if a { match n { 0 => return, _ => panic!("arm") } } else { work(); }
    if a { if b { panic!() } else { return } } else { work(); }
    if a { panic!() } else if b { return; } else { work(); }
    if a { match n { 0 if b => return, _ => panic!() } } else { work(); }
    if a { match n { 0 => return, _ => work() } } else { work(); }
    let _ = if a { panic!() } else { 1 };
}
mod shadowed {
    macro_rules! panic { ($message:literal) => {{}} }
    fn check(a: bool) { if a { panic!("shadowed"); } else { super::work(); } }
}
"#,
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
            " else { work(); }",
            " else { work(); }",
            " else { work(); }",
            " else { work(); }",
            " else { return }",
            " else if b { return; } else { work(); }",
        ]
    );
}

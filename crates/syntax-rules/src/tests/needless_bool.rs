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

#[test]
fn lowers_opposite_wrapped_boolean_guards_for_resolution() {
    let parsed = SourceFile::parse(
        r#"struct Local(bool);
enum Choice { Left(bool), Right(bool) }
fn option(x: bool) -> Option<bool> {
    if x { return Some(false); }
    Some(true)
}
fn result(x: bool) -> Result<bool, ()> {
    if x { return Ok(true); }
    Ok(false)
}
fn local(x: bool) -> Local {
    if x { return Local(false); }
    Local(true)
}
fn mismatched(x: bool) -> Choice {
    if x { return Choice::Left(false); }
    Choice::Right(true)
}
fn same(x: bool) -> Option<bool> {
    if x { return Some(true); }
    Some(true)
}
fn call(x: bool) -> bool {
    if x { return make(false); }
    make(true)
}
fn make(x: bool) -> bool { x }
"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .filter_map(|branch| super::WrappedGuard::lower(&branch))
        .map(|site| tree.syntax().text().slice(site.range).to_string())
        .collect();
    assert_eq!(
        spans,
        [
            "if x { return Some(false); }\n    Some(true)",
            "if x { return Ok(true); }\n    Ok(false)",
            "if x { return Local(false); }\n    Local(true)",
            "if x { return Choice::Left(false); }\n    Choice::Right(true)",
            "if x { return make(false); }\n    make(true)",
        ]
    );
}

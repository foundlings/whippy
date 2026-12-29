use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| super::Test::lower(&node).is_some())
}

#[test]
fn distinguishes_supported_shapes() {
    assert!(lowers("fn sample() { if let Ok(_) = input {} }"));
    assert!(!lowers("fn sample() { if let Ok(5) = input {} }"));
}

#[test]
fn recognizes_only_single_direct_matches_patterns_and_ordinary_guards() {
    assert!(lowers("fn sample(x: Option<i32>) { let _ = matches!(x, Some(_)); }"));
    assert!(lowers("fn sample(x: Option<i32>, yes: bool) { let _ = matches!(x, None if yes); }"));
    assert!(lowers("fn sample(x: bool) { let _ = matches!(x, false); }"));
    assert!(!lowers("fn sample(x: Option<i32>) { let _ = matches!(x, Some(5)); }"));
    assert!(!lowers("fn sample(x: Option<i32>) { let _ = matches!(x, Some(_) | None); }"));
    assert!(!lowers(
        "fn sample(x: Option<i32>) { let _ = matches!(x, None if let Some(y) = x && y > 0); }"
    ));
}

#[test]
fn macro_marker_covers_the_complete_invocation() {
    let source = "fn sample(x: Option<i32>) { let _ = matches!(x, Some(_)); }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let call = tree.syntax().descendants().find_map(ra_ap_syntax::ast::MacroCall::cast);
    let site = tree.syntax().descendants().find_map(super::Test::lower);
    assert_eq!(call.map(|call| call.syntax().text_range()), site.map(|site| site.range));
}

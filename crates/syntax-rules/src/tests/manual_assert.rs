use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn accepts_direct_string_panics_and_rejects_near_misses() {
    let parsed = SourceFile::parse(
        r#"fn check(flag: bool) {
    if flag { panic!("first"); }
    if !flag { panic!("second") }
    if let true = flag { panic!("let condition"); }
    if flag { panic!(format!("nested")); }
    if flag { work(); panic!("extra"); }
    if flag { panic!("extra"); work() }
    if flag { todo!("other macro"); }
    if flag { panic!("else"); } else { () }
    if flag &&
        !flag { panic!("multiline condition"); }
}
fn work() {}
"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let candidates: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .filter_map(|branch| super::check(&branch))
        .collect();
    assert_eq!(candidates.len(), 2);
}

#[test]
fn rejects_shadowed_panic_macro() {
    let parsed = SourceFile::parse(
        r#"macro_rules! panic { ($message:literal) => {{}} }
fn check(flag: bool) {
    if flag { panic!("first"); }
}
"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let candidates: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .filter_map(|branch| super::check(&branch))
        .collect();
    assert!(candidates.is_empty());
}

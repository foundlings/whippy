use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

fn count(source: &str) -> usize {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::LetStmt::cast(node.clone()).and_then(|_| super::check(&node)))
        .count()
}

#[test]
fn finds_simple_binding_and_skips_direct_mutation() {
    assert_eq!(count("fn f() { let mut value = 1; let _ = value; }"), 1);
    assert_eq!(count("fn f() { let mut value = 1; value += 1; }"), 0);
    assert_eq!(
        count("fn f() { let mut value = Vec::new(); value.push(1); }"),
        0
    );
}

use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_wrapped_call_and_quiets_direct_call() {
    let parsed = SourceFile::parse(
        "struct Pair(i32); fn value() -> i32 { 1 } fn f() { Pair(value()); value(); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect();
    assert_eq!(found.len(), 1);
}

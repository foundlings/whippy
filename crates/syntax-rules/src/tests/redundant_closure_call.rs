use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_immediate_zero_argument_closure_call() {
    let parsed = SourceFile::parse(
        "fn f() { let _value = (|| 1)(); let closure = |x| x; let _other = closure(2); }",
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

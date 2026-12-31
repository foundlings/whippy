use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_only_written_zero_argument_clone_methods() {
    let source = "fn f(value: std::rc::Rc<str>) { value.clone(); value.clone(1); value.copied(); std::rc::Rc::clone(&value); }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let root = parsed.tree();
    let text = root.syntax().text();
    let findings = root
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .map(|site| text.slice(site.range).to_string())
        .collect::<Vec<_>>();
    assert_eq!(findings, ["value.clone()"]);
}

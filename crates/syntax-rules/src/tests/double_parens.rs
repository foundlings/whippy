use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn spans_written_forms() {
    let parsed = SourceFile::parse(
        r#"fn f(value: u8) {
    let _ = ((value));
    let _ = ((value,));
    let _ = (());
    let _ = (value + 1) * 2;
    call((value));
    value.method((value));
    call((value, value));
    call((value), value);
}"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(
        spans,
        ["((value))", "((value,))", "(())", "(value)", "(value)"]
    );
}

#[test]
fn discovers_written_assertion_and_macro_template_sites() {
    let parsed = SourceFile::parse(
        "fn main() { assert_eq!(((1, 2)), (1, 2)); macro_rules! repeated { () => { ((3)) }; } let _ = repeated!(); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| super::macro_sites(&node))
        .count();
    assert_eq!(sites, 2);
}

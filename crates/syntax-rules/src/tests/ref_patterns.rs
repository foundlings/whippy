use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn finds_written_immutable_ref_bindings() {
    let source = "fn bindings(opt: Option<u32>) { let ref value = opt; if let Some(ref item) = opt {} match opt { Some(ref n) => (), None => () } let mut other = 1; let ref mut m = other; let borrow = &opt; } fn param(ref input: u8) {}";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());

    let root = parsed.tree();
    let text = root.syntax().text();
    let findings = root
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| text.slice(candidate.range).to_string())
        .collect::<Vec<_>>();
    assert_eq!(findings, ["ref value", "ref item", "ref n", "ref input"]);
}

#[test]
fn excludes_mutable_bindings_and_automatically_derived_impls() {
    let source = "struct Record; #[automatically_derived] impl Record { fn skip() { let ref ignored = 3; } } fn written() { let mut value = 3; let ref mut mutable = value; }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());

    let root = parsed.tree();
    let findings = root
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(findings, 0);
}

#[test]
fn keeps_lint_allow_by_default() {
    assert_eq!(super::LINT.default, whippy_levels::Level::Allow);
}

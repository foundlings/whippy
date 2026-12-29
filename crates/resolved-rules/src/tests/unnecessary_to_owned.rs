use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_the_written_candidates() {
    let source = "fn f() { take(&text.to_owned()); take(text.to_owned()); take(&text.to_string()); take(&text.clone()); }";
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
    assert_eq!(
        findings,
        ["&text.to_owned()", "text.to_owned()", "&text.to_string()"]
    );
}

#[test]
fn lowers_owned_conversion_arguments_for_worker_proof() {
    let source =
        "fn consume<T: AsRef<str>>(_: T) {} fn f(text: &str) { consume(text.to_owned()); }";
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
    assert_eq!(findings, ["text.to_owned()"]);
}

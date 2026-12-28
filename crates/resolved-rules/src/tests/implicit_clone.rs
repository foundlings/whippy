use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_the_written_candidates() {
    let source = "fn f() { first.to_owned(); second.to_path_buf(); third.to_vec(); ignored.clone(); first.to_owned(1); }";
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
        ["first.to_owned()", "second.to_path_buf()", "third.to_vec()"]
    );
}

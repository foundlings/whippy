use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_the_written_candidates() {
    let source = "fn f() { let &ref x = y; let &[ref a, ..] = b; let &(_, ref c) = d; let &ref mut z = q; match x { (&ref a | &ref a) => {} } }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let root = parsed.tree();
    let text = root.syntax().text();
    let findings = root
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|site| text.slice(site.range).to_string())
        .collect::<Vec<_>>();
    assert_eq!(findings, ["&ref x", "&[ref a, ..]", "&(_, ref c)"]);
}

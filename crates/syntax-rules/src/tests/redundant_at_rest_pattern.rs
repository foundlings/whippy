use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_the_slice_with_only_the_rest_binding() {
    let source =
        "fn f() { let [ref mut whole @ ..] = a; let [first, rest @ ..] = b; let [..] = c; }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let sites = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .filter_map(|site| {
            source.get(usize::from(site.range.start())..usize::from(site.range.end()))
        })
        .collect::<Vec<_>>();
    assert_eq!(sites, ["[ref mut whole @ ..]"]);
}

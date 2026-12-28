use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn consolidates_all_wildcards_and_reports_individual_mixed_fields() {
    let source = "fn f() { match x { R { a: _, b: _ } => (), R { a: _, b: 0, c: _, .. } => (), R { .. } => () } }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let mut candidates = Vec::new();
    for node in file.tree().syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    let sites = candidates
        .into_iter()
        .filter_map(|site| {
            source.get(usize::from(site.range.start())..usize::from(site.range.end()))
        })
        .collect::<Vec<_>>();
    assert_eq!(sites, ["R { a: _, b: _ }", "a: _", "c: _"]);
}

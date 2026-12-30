use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_only_known_standard_numeric_modules() {
    let tree = SourceFile::parse(
        "fn f() { let _ = std::f64::NAN; let _ = std::u32::MAX; let _ = custom::f64::NAN; let _ = std::f64::consts::PI; }",
        Edition::Edition2024,
    )
    .tree();
    use whippy_evidence::{Answer, Fact, Facts, Provenance};
    let mut sites = super::Sites::default();
    for node in tree.syntax().descendants() {
        sites.observe(&node, Edition::Edition2024);
    }
    let sites = sites.finish(tree.syntax());
    let facts = Facts::from_iter(sites.iter().map(|site| {
        let path = tree.syntax().text().slice(site.range).to_string();
        Fact {
            ask: site.ask,
            provenance: Provenance::Source,
            answer: Answer::Listed(path.strip_prefix("std::").map(str::to_owned)),
        }
    }));
    let reports: Vec<_> = sites
        .iter()
        .filter_map(|site| site.check(&facts, None, None))
        .collect();
    assert_eq!(reports.len(), 2);
    assert_eq!(
        reports
            .iter()
            .filter_map(|(_, edit)| edit.as_deref())
            .collect::<Vec<_>>(),
        ["f64::NAN", "u32::MAX"]
    );
    assert!(
        sites
            .iter()
            .all(|site| site.check(&facts, None, Some((1, 42))).is_none())
    );
    assert!(
        sites
            .iter()
            .all(|site| site.check(&Facts::default(), None, None).is_none())
    );
}

#[test]
fn preserves_written_ranges_for_templates_and_earlier_alias_uses() {
    let source = "macro_rules! bounds { () => { std::u8::MAX }; } fn f() { let _ = limit; use std::u16::MIN as limit; }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let mut sites = super::Sites::default();
    for node in tree.syntax().descendants() {
        sites.observe(&node, Edition::Edition2024);
    }
    let mut ranges: Vec<_> = sites
        .finish(tree.syntax())
        .into_iter()
        .map(|site| tree.syntax().text().slice(site.range).to_string())
        .collect();
    ranges.sort();
    assert_eq!(ranges, ["limit", "std::u16::MIN", "std::u8::MAX"]);
}

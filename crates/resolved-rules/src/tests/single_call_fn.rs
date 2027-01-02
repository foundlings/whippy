use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn lowers_private_function_definitions_and_preserves_the_full_span() {
    let parsed = SourceFile::parse(
        "fn direct() {} pub fn exported() {} trait Job { fn run() {} fn required(&self); } impl Job for () { fn run(&self) {} }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 2);
    assert!(sites.iter().all(|site| {
        parsed
            .tree()
            .syntax()
            .text()
            .slice(site.range)
            .to_string()
            .contains("fn ")
    }));
}

#[test]
fn requires_single_call_evidence() {
    let parsed = SourceFile::parse("fn direct() {}", Edition::Edition2024);
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node));
    assert!(site.is_some());
    if let Some(site) = site {
        assert!(site.check(&Facts::default()).is_none());
        let facts = [Fact {
            ask: site.question(),
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        }]
        .into_iter()
        .collect();
        assert_eq!(site.question().want, Want::SingleCallFn);
        assert!(site.check(&facts).is_some());
    }
}

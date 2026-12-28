use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Span};

#[test]
fn a_manual_ord_keeps_its_location_and_the_derived_companion() {
    let source = SourceFile::parse(
        "#[derive(PartialOrd)] struct Entry; impl Ord for Entry {}",
        Edition::Edition2024,
    )
    .tree();
    let found = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .find_map(|implementation| super::lower(&implementation, super::WrittenOrder::Ord));
    let Some(site) = found else {
        assert!(found.is_some());
        return;
    };
    let facts = Facts::from_iter([Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Spans(vec![Span { start: 9, end: 19 }]),
    }]);
    let found = site.check(&facts);
    let Some(finding) = found else {
        assert!(found.is_some());
        return;
    };
    assert_eq!(
        source
            .syntax()
            .text()
            .slice(finding.candidate.range)
            .to_string(),
        "impl Ord for Entry {}"
    );
    assert_eq!(
        finding
            .companion
            .map(|range| source.syntax().text().slice(range).to_string()),
        Some("PartialOrd".to_owned())
    );
}

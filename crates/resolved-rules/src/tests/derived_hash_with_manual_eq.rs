use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Span};

#[test]
fn the_finding_points_at_the_resolved_hash_derive() {
    let source = SourceFile::parse(
        "#[derive(Hash)] struct Entry; impl PartialEq for Entry {}",
        Edition::Edition2024,
    )
    .tree();
    let site = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .find_map(|implementation| super::lower(&implementation));
    assert_eq!(
        site.and_then(|site| {
            let facts = Facts::from_iter([Fact {
                ask: site.ask(),
                provenance: Provenance::Source,
                answer: Answer::Spans(vec![Span { start: 9, end: 13 }]),
            }]);
            site.check(&facts).map(|finding| {
                source
                    .syntax()
                    .text()
                    .slice(finding.candidate.range)
                    .to_string()
            })
        })
        .as_deref(),
        Some("Hash")
    );
}

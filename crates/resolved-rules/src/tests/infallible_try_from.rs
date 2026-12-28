use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn a_finding_requires_positive_worker_evidence() {
    let source = SourceFile::parse(
        "#[allow(dead_code)] impl TryFrom<u8> for Entry { type Error = Void; }",
        Edition::Edition2024,
    )
    .tree();
    let site = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .map(|implementation| super::lower(&implementation))
        .next();
    assert!(site.is_some());
    assert_eq!(
        site.and_then(|site| {
            let facts = Facts::from_iter([Fact {
                ask: site.ask(),
                provenance: Provenance::Source,
                answer: Answer::Holds(true),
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
        Some("impl TryFrom<u8> for Entry { type Error = Void; }")
    );
}

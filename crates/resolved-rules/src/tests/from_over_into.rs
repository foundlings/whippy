use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn a_finding_requires_positive_worker_evidence() {
    let source = SourceFile::parse(
        "#[allow(dead_code)] impl Into<u8> for Entry { fn into(self) -> u8 { 0 } }",
        Edition::Edition2024,
    )
    .tree();
    let site = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .filter_map(|implementation| super::lower(&implementation))
        .next();
    assert!(site.is_some());
    assert_eq!(
        site.and_then(|site| {
            let facts = Facts::from_iter([Fact {
                ask: site.ask(),
                provenance: Provenance::Source,
                answer: Answer::Holds(false),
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
        None
    );
}

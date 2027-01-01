use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn reports_the_whole_written_impl_only_with_worker_evidence() {
    let source = SourceFile::parse(
        "impl std::iter::Iterator for Count { fn next(&mut self) -> Option<u8> { None } }",
        Edition::Edition2024,
    )
    .tree();
    let site = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .filter(super::has_next_method)
        .map(|implementation| super::lower(&implementation))
        .next();
    assert!(site.is_some());
    let finding = site.as_ref().and_then(|site| {
        let facts = Facts::from_iter([Fact {
            ask: site.ask(),
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        }]);
        site.check(&facts)
    });
    assert_eq!(
        finding
            .map(|finding| {
                source
                    .syntax()
                    .text()
                    .slice(finding.candidate.range)
                    .to_string()
            })
            .as_deref(),
        Some("impl std::iter::Iterator for Count { fn next(&mut self) -> Option<u8> { None } }")
    );
}

#[test]
fn excludes_impls_without_a_written_next_method() {
    let source = SourceFile::parse("impl Other for Count {}", Edition::Edition2024).tree();
    let implementation = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .next();
    assert!(!implementation.as_ref().is_some_and(super::has_next_method));
}

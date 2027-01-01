use crate::uninhabited_references::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn lowers_written_return_references_and_dereferences() {
    let source = SourceFile::parse(
        "enum Empty {} fn returned() -> &'static Empty { loop {} } fn read(value: &Empty) { let _ = *value; } fn ordinary() -> u32 { 1 }",
        Edition::Edition2024,
    )
    .tree();
    let sites = source
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    for site in sites {
        assert!(site.range.start() < site.range.end());
        let facts: Facts = [Fact {
            ask: site.ask(),
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        assert!(site.check(&facts).is_some());
        assert!(site.check(&Facts::default()).is_none());
    }
}

#[test]
fn ignores_non_reference_returns_and_non_dereference_prefixes() {
    let source = SourceFile::parse(
        "fn value() -> u32 { 1 } fn negate(value: i32) { let _ = -value; }",
        Edition::Edition2024,
    )
    .tree();
    assert!(
        source
            .syntax()
            .descendants()
            .filter_map(|node| Site::lower(&node))
            .next()
            .is_none()
    );
}

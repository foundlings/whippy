use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, FloatComparison, Provenance};

#[test]
fn requires_float_evidence_and_limits_edits_to_scalars() {
    let parsed = SourceFile::parse(
        "fn f() { x != y; x < y; } fn eq() { x == y; }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
    for site in sites {
        assert!(site.check(&Facts::default()).is_none());
        for kind in [
            FloatComparison::Scalar,
            FloatComparison::Array,
            FloatComparison::Excluded,
        ] {
            let facts = Facts::from_iter([Fact {
                ask: site.question(),
                answer: Answer::FloatComparison(kind),
                provenance: Provenance::Source,
            }]);
            assert_eq!(
                site.check(&facts).map(|(_, edit)| edit),
                match kind {
                    FloatComparison::Scalar => Some(Some("(x - y).abs() > error_margin")),
                    FloatComparison::Array => Some(None),
                    FloatComparison::Excluded => None,
                }
            );
        }
    }
}

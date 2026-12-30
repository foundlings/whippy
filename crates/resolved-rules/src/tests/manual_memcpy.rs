use super::Site;
use whippy_evidence::{Answer, Fact, Facts, Provenance};
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn requires_two_indexed_places() {
    let source = SourceFile::parse(
        "fn f(a: &[u8], b: &mut [u8]) { for i in 0..a.len() { b[i] = a[i]; } for i in 0..a.len() { let _ = a[i]; } }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::ForExpr::cast)
        .filter_map(|loop_| Site::lower(&loop_))
        .collect();
    assert_eq!(sites.len(), 1);
    for site in sites {
        assert!(site.check(&Facts::default()).is_none());
        let facts = [Fact {
            ask: site.ask(),
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        assert!(site.check(&facts).is_some());
    }
}

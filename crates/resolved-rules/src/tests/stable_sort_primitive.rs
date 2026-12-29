use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn only_no_argument_sort_with_confirmed_slice_elements() {
    let parsed = SourceFile::parse(
        "fn f(){ x.sort(); other.sort(7); x.sort_unstable(); x.sort_by_key(key); }",
        Edition::Edition2024,
    );
    let tree = parsed.tree();
    let candidates: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| Site::lower(&call))
        .collect();
    assert_eq!(candidates.len(), 1);
    for site in candidates {
        assert!(site.check(&Facts::default()).is_none());
        assert_eq!(
            tree.syntax().text().slice(site.range).to_string(),
            "x.sort()"
        );
        for proven in [false, true] {
            let facts: Facts = [Fact {
                ask: site.ask(),
                answer: Answer::Holds(proven),
                provenance: Provenance::Source,
            }]
            .into_iter()
            .collect();
            assert_eq!(site.check(&facts).is_some(), proven);
        }
    }
}

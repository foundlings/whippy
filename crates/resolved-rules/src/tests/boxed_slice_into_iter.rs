use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, IteratorMap, Provenance, Want};

#[test]
fn requires_the_scoped_core_iteration_fact() {
    let tree = SourceFile::parse(
        "fn f() { make_value().into_iter(); make_value().iter(); }",
        Edition::Edition2018,
    )
    .tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .collect();
    let [site] = sites.as_slice() else {
        assert_eq!(sites.len(), 1);
        return;
    };
    assert_eq!(site.lint.name, "boxed_slice_into_iter");
    assert_eq!(
        site.question().want,
        Want::IteratorMap(IteratorMap::ShadowedBoxedSliceIntoIter)
    );
    assert!(site.check(&Facts::default()).is_none());
    let facts = [Fact {
        ask: site.question(),
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());
}

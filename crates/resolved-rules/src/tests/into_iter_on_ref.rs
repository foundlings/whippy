use super::lower;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn borrowed_receiver_only() {
    let source = SourceFile::parse(
        "fn f(xs: &Vec<u8>, owned: Vec<u8>) { xs.into_iter(); (&owned).into_iter(); owned.into_iter(); }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| lower(&call))
        .collect();
    assert_eq!(sites.len(), 2);
    for site in sites {
        assert!(site.check(&whippy_evidence::Facts::default()).is_none());
    }
}

#[test]
fn shadowed_iteration_queries_are_separate_from_borrowed_receivers() {
    use whippy_evidence::{Answer, Fact, Facts, Provenance};

    let source = SourceFile::parse(
        "fn f(array: [u8; 2], boxed: Box<[u8]>, borrowed: &[u8]) { array.into_iter(); boxed.into_iter(); borrowed.into_iter(); }",
        Edition::Edition2024,
    );
    let calls: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .collect();
    let shadowed: Vec<_> = calls
        .iter()
        .filter_map(|call| super::lower_shadowed(call))
        .collect();
    assert_eq!(shadowed.len(), 3);
    for [array, boxed] in shadowed {
        assert_eq!(array.lint.name, "array_into_iter");
        assert_eq!(boxed.lint.name, "boxed_slice_into_iter");
        assert!(array.check(&Facts::default()).is_none());
        assert!(boxed.check(&Facts::default()).is_none());
        let facts: Facts = [array, boxed]
            .into_iter()
            .map(|site| Fact {
                ask: site.question(),
                provenance: Provenance::Source,
                answer: Answer::Holds(true),
            })
            .collect();
        assert!(array.check(&facts).is_some());
        assert!(boxed.check(&facts).is_some());
    }
}

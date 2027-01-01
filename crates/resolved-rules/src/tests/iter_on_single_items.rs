use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn lowers_singleton_iterator_calls_and_assertion_arguments() {
    let parsed = SourceFile::parse(
        "fn f() { let _ = [1].iter(); let _ = [1].iter_mut(); let _ = [1].into_iter(); assert_eq!(Some(1).iter().next(), Some(&1)); let _: std::slice::Iter<'_, i32> = [1].iter(); let _ = if true { [1].iter() } else { [2].iter() }; let _ = [1, 2].iter(); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 4);
    assert!(
        sites
            .iter()
            .all(|site| site.question().want == Want::SingleIterator)
    );
}

#[test]
fn requires_worker_evidence_before_offering_the_replacement() {
    let parsed = SourceFile::parse("fn f() { let _ = [7].iter(); }", Edition::Edition2024);
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .flat_map(|call| super::Site::lower(call.syntax()))
        .collect();
    assert_eq!(sites.len(), 1);
    if let Some(site) = sites.first() {
        assert!(site.check(&Facts::default()).is_none());
        let facts = [Fact {
            ask: site.question(),
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        }]
        .into_iter()
        .collect();
        let finding = site.check(&facts);
        assert!(finding.is_some());
        if let Some((candidate, edit)) = finding {
            assert_eq!(candidate.lint.name, "clippy::iter_on_single_items");
            assert_eq!(edit.replacement, "std::iter::once(&7)");
        }
    }
}

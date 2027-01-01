use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn lowers_only_iterator_search_consumers() {
    let source = SourceFile::parse(
        "fn f() { (0..).find(|_| true); (0..).position(|_| true); (0..).all(|_| true); (0..).any(|_| true); (0..).count(); (0..).take(2).find(|_| true); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 4);
    assert!(
        sites
            .iter()
            .all(|site| site.ask().want == Want::PossibleInfiniteConsumer)
    );
    assert!(sites.iter().all(|site| !site.range.is_empty()));
}

#[test]
fn reports_only_confirmed_worker_evidence() {
    let source = SourceFile::parse("fn f() { (0..).find(|_| true); }", Edition::Edition2024);
    let site = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node));
    assert!(site.is_some());
    if let Some(site) = site {
        let facts: Facts = [Fact {
            ask: site.ask(),
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        }]
        .into_iter()
        .collect();
        let candidate = site.check(&facts);
        assert!(candidate.is_some_and(|candidate| {
            candidate.range == site.range && candidate.lint.name == "clippy::maybe_infinite_iter"
        }));
    }
}

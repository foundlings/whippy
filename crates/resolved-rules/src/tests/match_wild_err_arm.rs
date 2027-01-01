use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn lowers_only_unqualified_wild_error_patterns() {
    let source = SourceFile::parse(
        "fn f(value: Result<(), ()>) { match value { Err(_) => panic!(), Err(_error) => panic!(), other::Err(_) => panic!(), Err(error) => panic!(), Ok(()) => (), } }",
        Edition::Edition2024,
    );
    let sites = source.tree().syntax().descendants().filter_map(|node| super::Site::lower(&node)).collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    assert!(sites.iter().all(|site| site.ask().want == Want::WildErrorPanic));
    assert!(sites.iter().all(|site| site.range().len() > 0));
}

#[test]
fn reports_only_confirmed_worker_evidence() {
    let source = SourceFile::parse("fn f(value: Result<(), ()>) { match value { Err(_error) => panic!(), _ => (), } }", Edition::Edition2024);
    let site = source.tree().syntax().descendants().find_map(|node| super::Site::lower(&node));
    assert!(site.is_some());
    if let Some(site) = site {
        let ask = site.ask();
        let facts: Facts = [Fact { ask, provenance: Provenance::Source, answer: Answer::Holds(true) }].into_iter().collect();
        let report = site.check(&facts);
        assert!(report.is_some_and(|(candidate, note)| candidate.range == site.range() && note.contains("Err(_error)")));
    }
}

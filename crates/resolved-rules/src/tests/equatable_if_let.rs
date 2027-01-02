use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn sites(source: &str) -> Vec<Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

#[test]
fn lowers_only_closed_value_patterns() {
    let found = sites("fn f(x: Option<u8>) { if let Some(4) = x {} if let Some(_) = x {} if let Some(v) = x {} if let 1..=4 = 2 {} if let 2 | 3 = 2 {} }");
    assert_eq!(found.len(), 1);
}

#[test]
fn uses_worker_evidence_to_choose_the_replacement() {
    let source = "fn f(x: u8) { if let 4 = x {} }";
    let found = sites(source);
    let Some(site) = found.first() else { return; };
    let ask = site.asks().into_iter().next();
    assert!(ask.is_some_and(|query| query.want == Want::PatternEquality));
    if let Some(ask) = ask {
        let facts = [Fact { ask, provenance: Provenance::Source, answer: Answer::Holds(true) }]
            .into_iter().collect::<Facts>();
        assert_eq!(site.edit(&facts).map(|edit| edit.replacement), Some("x == 4".to_owned()));
    }
}

#[test]
fn uses_matches_when_equality_is_unavailable() {
    let found = sites("fn f(x: u8) { if let 4 = x {} }");
    let Some(site) = found.first() else { return; };
    let Some(ask) = site.asks().into_iter().next() else { return; };
    let facts = [Fact { ask, provenance: Provenance::Source, answer: Answer::Holds(false) }]
        .into_iter().collect::<Facts>();
    assert_eq!(site.edit(&facts).map(|edit| edit.replacement), Some("matches!(x, 4)".to_owned()));
}

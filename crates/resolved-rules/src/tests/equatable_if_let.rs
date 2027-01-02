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
    let found = sites(
        "fn f(x: Option<u8>) { if let Some(4) = x {} if let Some(_) = x {} if let Some(v) = x {} if let 1..=4 = 2 {} if let 2 | 3 = 2 {} }",
    );
    assert_eq!(found.len(), 1);
}

#[test]
fn requires_known_evidence_and_selects_the_matching_edit() {
    let found = sites("fn f(x: u8) { if let 4 = x {} }");
    assert_eq!(found.len(), 1);
    for site in found {
        assert!(site.check(&Facts::default()).is_none());
        let asks = site.asks();
        assert_eq!(asks.len(), 1);
        for ask in asks {
            assert_eq!(ask.want, Want::PatternEquality);
            for (answer, expected) in [(true, "x == 4"), (false, "matches!(x, 4)")] {
                let facts = [Fact {
                    ask,
                    provenance: Provenance::Source,
                    answer: Answer::Holds(answer),
                }]
                .into_iter()
                .collect::<Facts>();
                assert_eq!(
                    site.check(&facts).map(|(_, text)| text).as_deref(),
                    Some(expected)
                );
            }
        }
    }
}

use super::*;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Fact, Provenance, Reason};

fn site(source: &str) -> Option<Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
}

fn facts(site: &Site, standard: bool, needs_drop: Option<bool>) -> Facts {
    site.asks()
        .into_iter()
        .map(|ask| {
            let answer = if matches!(ask.want, Want::StandardItem(_)) {
                Answer::Holds(standard)
            } else if matches!(
                ask.want,
                Want::DropsCopy | Want::DropsReference | Want::MustUse
            ) {
                Answer::Holds(false)
            } else if matches!(ask.want, Want::NeedsDrop) {
                needs_drop.map_or(Answer::Unavailable(Reason::UnknownType), Answer::Holds)
            } else {
                Answer::Unavailable(Reason::UnknownType)
            };
            Fact {
                ask,
                answer,
                provenance: Provenance::Source,
            }
        })
        .collect()
}

#[test]
fn reports_only_proven_standard_non_drop_calls() {
    let found = site("fn f(value: Foo) { std::mem::drop(value); }");
    assert!(found.is_some());
    if let Some(found) = found {
        assert!(found.check(&facts(&found, true, Some(false))).is_some());
        assert!(found.check(&facts(&found, false, Some(false))).is_none());
        assert!(found.check(&facts(&found, true, Some(true))).is_none());
        assert!(found.check(&facts(&found, true, None)).is_none());
    }
    assert!(site("fn f(value: Foo) { custom::drop(value); }").is_some());
}

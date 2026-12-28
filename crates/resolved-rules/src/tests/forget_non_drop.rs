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

fn facts(site: &Site, standard: bool, copy: bool, needs_drop: Option<bool>) -> Facts {
    site.asks()
        .into_iter()
        .map(|ask| {
            let answer = match ask.want {
                Want::StandardItem(_) => Answer::Holds(standard),
                Want::ForgetsCopy => Answer::Holds(copy),
                Want::ForgetsReference => Answer::Holds(false),
                Want::NeedsDrop => needs_drop
                    .map(Answer::Holds)
                    .unwrap_or(Answer::Unavailable(Reason::UnknownType)),
                _ => Answer::Unavailable(Reason::UnknownType),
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
    let found = site("fn f(value: Foo) { std::mem::forget(value); }");
    assert!(found.is_some());
    if let Some(found) = found {
        assert!(
            found
                .check(&facts(&found, true, false, Some(false)))
                .is_some()
        );
        assert!(
            found
                .check(&facts(&found, false, false, Some(false)))
                .is_none()
        );
        assert!(
            found
                .check(&facts(&found, true, true, Some(false)))
                .is_none()
        );
        assert!(
            found
                .check(&facts(&found, true, false, Some(true)))
                .is_none()
        );
        assert!(found.check(&facts(&found, true, false, None)).is_none());
    }
}

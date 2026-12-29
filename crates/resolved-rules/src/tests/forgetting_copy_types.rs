use crate::{Calling, forgetting_copy_types};
use ra_ap_syntax::TextRange;
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_copy_evidence() {
    let site = Calling {
        range: TextRange::new(0.into(), 10.into()),
        drop_exempt_match_arm: false,
    };
    let facts: Facts = std::iter::once(Fact {
        ask: forgetting_copy_types::question(site),
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    })
    .collect();
    assert!(forgetting_copy_types::check(site, &facts).is_some());
    assert!(forgetting_copy_types::check(site, &Facts::default()).is_none());
}

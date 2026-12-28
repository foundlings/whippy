use crate::{Calling, forgetting_references};
use ra_ap_syntax::TextRange;
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_reference_evidence() {
    let site = Calling {
        range: TextRange::new(0.into(), 10.into()),
        drop_exempt_match_arm: false,
    };
    let facts: Facts = std::iter::once(Fact {
        ask: forgetting_references::question(site),
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    })
    .collect();
    assert!(forgetting_references::check(site, &facts).is_some());
    assert!(forgetting_references::check(site, &Facts::default()).is_none());
}

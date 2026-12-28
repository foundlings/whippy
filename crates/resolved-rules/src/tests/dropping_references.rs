use crate::{Calling, dropping_references};
use ra_ap_syntax::TextRange;
use whippy_evidence::{Answer, Fact, Facts, Provenance};

fn positive_facts(site: Calling) -> Facts {
    std::iter::once(Fact {
        ask: dropping_references::question(site),
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    })
    .collect()
}

#[test]
fn requires_reference_evidence_and_skips_direct_match_arm_calls() {
    let site = Calling {
        range: TextRange::new(0.into(), 10.into()),
        drop_exempt_match_arm: false,
    };
    let facts = positive_facts(site);
    assert!(dropping_references::check(site, &facts).is_some());
    assert!(dropping_references::check(site, &Facts::default()).is_none());
    let match_arm = Calling {
        drop_exempt_match_arm: true,
        ..site
    };
    assert!(dropping_references::check(match_arm, &positive_facts(match_arm)).is_none());
}

use super::{Matching, check};
use crate::wildcard_enum_match_arm::{check as multiple, question};
use ra_ap_syntax::TextRange;
use whippy_evidence::{Answer, Fact, Facts, Provenance, Wildcard};

#[test]
fn one_query_never_reports_both_wildcard_lints() {
    let site = Matching {
        range: TextRange::new(0.into(), 60.into()),
    };
    for (kind, single, several) in [
        (Wildcard::None, None, None),
        (Wildcard::Single { start: 24 }, Some(24), None),
        (Wildcard::MultipleOrOpen { start: 51 }, None, Some(51)),
    ] {
        let facts: Facts = [Fact {
            ask: question(site),
            provenance: Provenance::Source,
            answer: Answer::Wildcard(kind),
        }]
        .into_iter()
        .collect();
        assert_eq!(
            check(site, &facts).map(|c| u32::from(c.range.start())),
            single
        );
        assert_eq!(
            multiple(site, &facts).map(|c| u32::from(c.range.start())),
            several
        );
    }
}

use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Reason};

#[test]
fn requires_standard_result_and_measured_error_layout() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn bad() -> Result<(), [u8; 256]> { Ok(()) }",
        Edition::CURRENT,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing site")?;
    assert!(site.check(&Facts::default()).is_none());
    let answers = [
        Answer::Listed(Some("result::Result".into())),
        Answer::Holds(false),
        Answer::Holds(true),
    ];
    let facts = site
        .questions()
        .zip(answers)
        .map(|(ask, answer)| Fact {
            ask,
            answer,
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    let small = site
        .questions()
        .map(|ask| Fact {
            ask,
            answer: if ask.want == whippy_evidence::Want::WrittenTypeSmallerThan(128) {
                Answer::Holds(true)
            } else if ask.want == whippy_evidence::Want::WrittenTypeSmallerThan(u64::MAX) {
                Answer::Holds(true)
            } else {
                Answer::Listed(Some("result::Result".into()))
            },
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&small).is_none());
    let unknown = site
        .questions()
        .map(|ask| Fact {
            ask,
            answer: if ask.want == whippy_evidence::Want::WrittenTypeSmallerThan(128) {
                Answer::Holds(false)
            } else if ask.want == whippy_evidence::Want::WrittenTypeSmallerThan(u64::MAX) {
                Answer::Unavailable(Reason::UnknownLayout)
            } else {
                Answer::Listed(Some("result::Result".into()))
            },
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&unknown).is_none());
    Ok(())
}

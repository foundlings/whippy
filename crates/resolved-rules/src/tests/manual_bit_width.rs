use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Reason};

fn reports(answer: Answer) -> Option<bool> {
    let source = SourceFile::parse(
        "#[clippy::msrv = \"1.97.0\"] fn f(x: u8) { let _ = u8::BITS - x.leading_zeros(); }",
        Edition::Edition2024,
    )
    .tree();
    let site = source
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))?;
    let ask = site.manual_question(None, None)?;
    let facts: Facts = [Fact {
        ask,
        answer,
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    Some(super::check(&site, &facts, None, None).is_some())
}

#[test]
fn requires_positive_matching_type_evidence() {
    assert_eq!(reports(Answer::Holds(true)), Some(true));
    assert_eq!(reports(Answer::Holds(false)), Some(false));
    assert_eq!(
        reports(Answer::Unavailable(Reason::UnknownType)),
        Some(false)
    );
}

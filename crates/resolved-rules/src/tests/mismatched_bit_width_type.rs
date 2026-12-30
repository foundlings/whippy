use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Reason};

fn reports(source: &str, mismatch: Answer) -> Option<bool> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))?;
    let ask = site.question(None, None)?;
    let facts: Facts = [Fact {
        ask,
        answer: mismatch,
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    Some(site.check(&facts, None, None).is_some())
}

#[test]
fn requires_resolved_width_mismatch() {
    assert_eq!(
        reports(
            "fn f(x: u16) { let _ = u8::BITS - x.leading_zeros(); }",
            Answer::Holds(true),
        ),
        Some(true)
    );
    assert_eq!(
        reports(
            "fn f(x: u8) { let _ = u8::BITS - x.leading_zeros(); }",
            Answer::Holds(false),
        ),
        Some(false)
    );
    assert_eq!(
        reports(
            "fn f(x: u16) { let _ = u8::BITS - x.leading_zeros(); }",
            Answer::Unavailable(Reason::UnknownType),
        ),
        Some(false)
    );
}

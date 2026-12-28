use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

fn reports(source: &str, actual: Type) -> Option<bool> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))?;
    let [ask] = site.asks();
    let facts: Facts = [Fact {
        ask,
        answer: Answer::Type(actual),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    Some(site.check(&facts).is_some())
}

#[test]
fn compares_written_bits_owner_with_resolved_receiver_integer() {
    assert_eq!(
        reports(
            "fn f(x: u16) { let _ = u8::BITS - x.leading_zeros(); }",
            Type::Integer("u16".to_owned()),
        ),
        Some(true)
    );
    assert_eq!(
        reports(
            "fn f(x: u8) { let _ = u8::BITS - x.leading_zeros(); }",
            Type::Integer("u8".to_owned()),
        ),
        Some(false)
    );
    assert_eq!(
        reports(
            "fn f(x: u16) { let _ = u8::BITS - x.leading_zeros(); }",
            Type::Other,
        ),
        Some(false)
    );
}

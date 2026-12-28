use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

fn reports(source: &str, standard: bool, input: &str) -> Option<bool> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))?;
    let [function, argument] = site.asks();
    let facts: Facts = [
        Fact {
            ask: function,
            answer: Answer::Holds(standard),
            provenance: Provenance::Source,
        },
        Fact {
            ask: argument,
            answer: Answer::Type(Type::Integer(input.to_owned())),
            provenance: Provenance::Source,
        },
    ]
    .into_iter()
    .collect();
    Some(site.check(&facts).is_some())
}

#[test]
fn requires_the_standard_try_from_and_a_proven_integer_widening() {
    assert_eq!(
        reports("fn f(x: u32) { let _ = u64::try_from(x); }", true, "u32"),
        Some(true)
    );
    assert_eq!(
        reports("fn f(x: u128) { let _ = u64::try_from(x); }", true, "u128"),
        Some(false)
    );
    assert_eq!(
        reports("fn f(x: u32) { let _ = u64::try_from(x); }", false, "u32"),
        Some(false)
    );
}

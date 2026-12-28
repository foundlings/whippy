use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

fn reports(source: &str, standard: bool) -> Option<bool> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))?;
    let facts: Facts = [Fact {
        ask: site.ask(),
        answer: Answer::Holds(standard),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    Some(site.check(&facts).is_some())
}

#[test]
fn requires_standard_size_of_and_literal_eight_in_either_order() {
    assert_eq!(
        reports(
            "use std::mem::size_of; fn f() { let _ = size_of::<u32>() * 8; }",
            true
        ),
        Some(true)
    );
    assert_eq!(
        reports(
            "use std::mem::size_of; fn f() { let _ = 8 * size_of::<u32>(); }",
            true
        ),
        Some(true)
    );
    assert_eq!(
        reports("fn f() { let _ = std::mem::size_of::<u32>() * 8; }", true),
        None
    );
    assert_eq!(
        reports(
            "use std::mem::size_of; fn f() { let _ = size_of::<u32>() * 8; }",
            false
        ),
        Some(false)
    );
}

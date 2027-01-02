use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, StandardItem, Want};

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

#[test]
fn integer_aliases_retain_the_written_name_and_have_local_edits() {
    for source in [
        "use std::mem::size_of; type Count = u32; fn f() { size_of::<Count>() * 8; }",
        "use std::mem::size_of; type Count = i64; fn f() { let bits = 8 * size_of::<Count>(); }",
    ] {
        let tree = SourceFile::parse(source, Edition::Edition2024).tree();
        let site = tree
            .syntax()
            .descendants()
            .find_map(|node| super::Site::lower(&node));
        assert!(site.is_some(), "expected manual bits site");
        let Some(site) = site else { continue };
        assert_eq!(
            site.ask().want,
            Want::StandardItem(StandardItem::IntegerSizeOf)
        );
        assert_eq!(site.replacement().as_deref(), Some("Count::BITS as usize"));
    }
}

#[test]
fn only_direct_statement_and_let_initializer_sites_have_edits() {
    for (source, expected) in [
        (
            "use std::mem::size_of; fn f() { size_of::<u16>() * 8; }",
            Some("u16::BITS as usize"),
        ),
        (
            "use std::mem::size_of; fn f() { let bits = size_of::<u16>() * 8; }",
            Some("u16::BITS as usize"),
        ),
        (
            "use std::mem::size_of; fn f() { consume(size_of::<u16>() * 8); }",
            None,
        ),
        (
            "use std::mem::size_of; fn f() { let bits = (size_of::<u16>() * 8) + 1; }",
            None,
        ),
    ] {
        let tree = SourceFile::parse(source, Edition::Edition2024).tree();
        let site = tree
            .syntax()
            .descendants()
            .find_map(|node| super::Site::lower(&node));
        let replacement = site.and_then(|site| site.replacement());
        assert_eq!(replacement.as_deref(), expected, "{source}");
    }
}

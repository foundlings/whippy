use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_first_mixed_field_and_handles_implicit_visibility() {
    let parsed = SourceFile::parse(
        "struct Named { pub visible: u8, private: u8, pub later: u8 } struct Tuple(pub u8, u8, pub u16); struct Conditional { pub first: u8, #[cfg(feature = \"other\")] hidden: u8, pub last: u8 } struct Uniform(pub u8, pub u8);",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let root = parsed.tree();
    let found = root
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 2);
    assert_eq!(
        found
            .iter()
            .map(|candidate| candidate.message)
            .collect::<Vec<_>>(),
        [
            "mixed usage of pub and non-pub fields",
            "mixed usage of pub and non-pub fields"
        ]
    );
    let named = found.first().map(|candidate| candidate.range);
    assert!(named.is_some_and(|range| range.is_empty()));
    assert_eq!(
        named.map(|range| root.syntax().text().slice(range).to_string()),
        Some(String::new())
    );
    let tuple = found.get(1).map(|candidate| candidate.range);
    assert!(tuple.is_some_and(|range| range.is_empty()));
}

#[test]
fn reports_public_visibility_span_when_private_fields_come_first() {
    let parsed = SourceFile::parse(
        "struct Mixed { first: u8, pub second: u8 }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let root = parsed.tree();
    let found = root
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect::<Vec<_>>();
    assert_eq!(
        found
            .first()
            .map(|candidate| root.syntax().text().slice(candidate.range).to_string()),
        Some("pub".to_owned())
    );
}

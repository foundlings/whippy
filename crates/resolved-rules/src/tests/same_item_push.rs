use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn recognizes_one_literal_push_in_a_for_loop() {
    let parsed = SourceFile::parse(
        "fn f(mut values: Vec<u8>) { for _ in 0..4 { values.push(7); } for _ in 0..4 { values.push(8); values.push(9); } }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
}

#[test]
fn recognizes_literal_and_direct_constant_sources() {
    let parsed = SourceFile::parse(
        "const VALUE: u8 = 7; fn f(mut values: Vec<u8>) { let before = 2; for _ in 0..4 { values.push(before); } for _ in 0..4 { let inside = 3; values.push(inside); } for _ in 0..4 { values.push(4); } for _ in 0..4 { values.push(VALUE); } let item = VALUE; for _ in 0..4 { values.push(item); } }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 5);
}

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

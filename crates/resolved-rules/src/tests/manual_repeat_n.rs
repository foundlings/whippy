use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn recognizes_written_standard_repeat_take_shapes() {
    let parsed = SourceFile::parse(
        "use std::iter::repeat; fn f() { let _ = repeat(1).take(3); let _ = std::iter::repeat(2).take(4); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 2);
}

use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_constants_and_statics_but_accepts_uppercase_names() {
    let source = "const bad: u8 = 1; static Bad: u8 = 2; const GOOD: u8 = 3; fn f<const bad_param: usize>() {}";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let found = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 3);
}

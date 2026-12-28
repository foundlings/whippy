use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_written_names_and_keeps_conventional_names_quiet() {
    let source = "struct S { BadField: i32 } fn BadName(BadParam: i32) { let BadLocal = BadParam; let _ = BadLocal; } fn good_name(good_arg: i32) { let good_local = good_arg; }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let found = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 4);
}

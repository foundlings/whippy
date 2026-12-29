use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_type_names_and_preserves_allowed_edge_underscores() {
    let source = "struct bad_type; #[repr(C)] struct bad_repr; struct _GoodType_; enum E { bad_variant } type bad_alias = E; trait bad_trait {} fn f<bad_param>() {}";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let found = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 5);
}

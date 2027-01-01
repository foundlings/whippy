use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn recognizes_the_qualified_predicate() {
    let file = SourceFile::parse(
        "fn f() { it.filter(std::option::Option::is_some); }",
        Edition::CURRENT,
    )
    .tree();
    let mut sites = file
        .syntax()
        .descendants()
        .filter_map(|node| crate::iter_filter::Site::lower(&node));
    assert_eq!(
        sites.next().map(|site| site.lint().name),
        Some(super::LINT.name)
    );
    assert!(sites.next().is_none());
}

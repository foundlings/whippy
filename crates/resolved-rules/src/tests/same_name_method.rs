use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Want;

#[test]
fn lowers_only_inherent_methods_and_asks_on_the_function() {
    let parsed = SourceFile::parse(
        "trait Named { fn same(&self); } struct Value; impl Value { pub fn same(&self) {} } impl Named for Value { fn same(&self) {} }",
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
    let site = sites.first().copied();
    assert!(site.is_some());
    if let Some(site) = site {
        assert_eq!(site.question().want, Want::SameNameMethod);
        assert!(u32::from(site.range.end()) < u32::from(site.question().span.end));
    }
}

#[test]
fn preserves_public_method_visibility_in_the_primary_range() {
    let parsed = SourceFile::parse(
        "struct Value; impl Value { pub fn same(&self) { let _ = 1; } }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node));
    assert!(site.is_some_and(|site| {
        parsed
            .tree()
            .syntax()
            .text()
            .slice(site.range)
            .to_string()
            .starts_with("pub fn same")
    }));
}

#[test]
fn starts_after_leading_comments_and_attributes() {
    let source = SourceFile::parse(
        "impl T { fn previous() {} // prior\n #[inline] pub fn run(&self)  {} }",
        Edition::Edition2024,
    )
    .tree();
    let ranges: Vec<_> = source
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .map(|site| source.syntax().text().slice(site.range).to_string())
        .collect();
    assert_eq!(ranges, ["fn previous()", "pub fn run(&self)"]);
}

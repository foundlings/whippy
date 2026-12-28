use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn selects_direct_inner_and_outer_attributes() {
    let parsed = SourceFile::parse(
        r##"#![doc = include_str!("a.md")]
#[cfg_attr(doc, doc = include_str!("b.md"))]
#[doc = other!("c.md")]
#[doc = include_str!("d.md")]
fn f() {}"##,
        Edition::CURRENT,
    );
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|hit| tree.syntax().text().slice(hit.range).to_string())
        .collect();
    assert_eq!(
        spans,
        [
            "#![doc = include_str!(\"a.md\")]",
            "#[doc = include_str!(\"d.md\")]"
        ]
    );
}

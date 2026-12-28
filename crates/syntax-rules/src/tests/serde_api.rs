use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn identifies_missing_string_visitor_method_and_ignores_local_trait()
-> Result<(), Box<dyn std::error::Error>> {
    let source =
        "impl<'a> serde::de::Visitor<'a> for Remote { fn visit_string(&self, _: String) {} }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let findings = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect::<Vec<_>>();
    assert_eq!(findings.len(), 1);
    let local = "mod serde { pub mod de { pub trait Visitor<'a> {} } } impl<'a> serde::de::Visitor<'a> for Remote { fn visit_string(&self, _: String) {} }";
    let local_file = SourceFile::parse(local, Edition::Edition2024);
    assert!(local_file.errors().is_empty());
    assert!(
        local_file
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .next()
            .is_none()
    );
    Ok(())
}

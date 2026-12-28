use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn constants_elide_structural_references_and_inherit_source_version() {
    let source = r#"
        const FOUND: (&'static str, &[&'static str]) = ("", &[]);
        const CALLBACK: fn(&'static str) = |_| {};
        #[clippy::msrv = "1.16"]
        mod old { const RETAINED: &'static str = ""; }
    "#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut candidates = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    assert_eq!(candidates.len(), 2);
    assert!(candidates.iter().all(|candidate| {
        source.get(std::ops::Range::from(candidate.range)) == Some("'static")
    }));
}

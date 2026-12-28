use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_direct_string_constructor_patterns() {
    let parsed = SourceFile::parse(
        "fn check() { let _ = Regex::new(\"(\"); let _ = Regex::new(\"a+\"); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    assert_eq!(
        parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| super::super::regex_pattern::Site::lower(&node))
            .count(),
        2
    );
}

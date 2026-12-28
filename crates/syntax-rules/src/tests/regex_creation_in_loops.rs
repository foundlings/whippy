use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn separates_loop_literals_from_dynamic_patterns() {
    let parsed = SourceFile::parse(
        "fn check(value: &str) { let _ = Regex::new(\"a+\"); while false { let _ = Regex::new(\"c+\"); } for _ in 0..2 { let _ = Regex::new(\"b+\"); let _ = Regex::new(value); } }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::super::regex_pattern::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
    assert!(sites.first().is_some_and(|site| !site.is_in_loop()));
    assert!(
        sites
            .get(1)
            .is_some_and(super::super::regex_pattern::Site::is_in_loop)
    );
    assert!(
        sites
            .get(2)
            .is_some_and(super::super::regex_pattern::Site::is_in_loop)
    );
}

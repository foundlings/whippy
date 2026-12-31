use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_partial_eq_self_comparison() {
    let parsed = SourceFile::parse(
        "struct A; impl PartialEq for A { fn eq(&self, other: &Self) -> bool { self == other } }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 1);
}

#[test]
fn skips_conditional_body() {
    let parsed = SourceFile::parse(
        "struct A; impl PartialEq for A { fn eq(&self, other: &Self) -> bool { if true { self == other } else { false } } }",
        Edition::Edition2024,
    );
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 0);
}

#[test]
fn tracks_the_written_operand_binding() {
    for (body, expected) in [
        ("self == rhs", 1),
        ("std::ptr::eq(self, rhs)", 0),
        ("let rhs = &0; self == rhs", 0),
        ("let other = &0; self == other", 0),
        ("let deferred = || self == rhs; false", 0),
    ] {
        let source =
            format!("impl PartialEq for Token {{ fn eq(&self, rhs: &Self) -> bool {{ {body} }} }}");
        let parsed = SourceFile::parse(&source, Edition::CURRENT);
        assert!(parsed.errors().is_empty());
        let count = parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .count();
        assert_eq!(count, expected, "{body}");
    }
}

use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn recognizes_only_an_entire_inferred_cast_target() {
    let parsed = SourceFile::parse(
        "fn f(x: u8) { let _ = x as _; let _ = x as *const _; let _ = x as Option<_>; let _ = x as u16; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert_eq!(
        found.first().map(|candidate| candidate.message),
        Some("using `as _` conversion")
    );
}

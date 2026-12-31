use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn recognizes_only_an_immediately_inferred_pointer_pointee() {
    let parsed = SourceFile::parse(
        "fn f(x: u8) { let _ = x as *const _; let _ = x as *mut _; let _ = x as *const u8; let _ = x as Option<*const _>; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 2);
    assert!(
        found
            .iter()
            .all(|candidate| candidate.message == "using inferred pointer cast")
    );
    let targets = found
        .iter()
        .map(|candidate| {
            parsed
                .tree()
                .syntax()
                .text()
                .slice(candidate.range)
                .to_string()
        })
        .collect::<Vec<_>>();
    assert_eq!(targets, ["*const _", "*mut _"]);
}

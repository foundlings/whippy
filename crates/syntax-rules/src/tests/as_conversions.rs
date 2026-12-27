use ra_ap_syntax::{AstNode, SourceFile, Edition};
#[test]
fn distinguish_nested_casts_from_aliases_and_macro_tokens() {
    let parsed = SourceFile::parse(
        "use m::X as Y; fn f(x:u8){let y=x as u16 as u64; m!(x as i32);}",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let spans = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| candidate.range)
        .collect::<Vec<_>>();
    let [outer, inner] = spans.as_slice() else {
        assert_eq!(spans.len(), 2);
        return;
    };
    assert_eq!(outer.start(), inner.start());
    assert!(outer.end() > inner.end());
}

use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn finds_only_bounds_on_the_same_parameter() {
    let source =
        "fn f<'a, 'b: 'a, U: Copy, V: Copy>() where U: Send, 'b: 'static, Vec<V>: Send, U: Sync {}";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut candidates = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    let subjects: Vec<_> = candidates
        .iter()
        .filter_map(|candidate| source.get(std::ops::Range::from(candidate.range)))
        .collect();
    assert_eq!(subjects, ["'b", "U", "U"]);
}

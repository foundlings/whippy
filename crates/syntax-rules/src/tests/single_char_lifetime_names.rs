use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_only_short_lifetime_declarations_with_the_full_token_span() {
    let source = "
        struct Pair<'a, 'b>(&'a str, &'b str);
        impl<'x, 'y> Pair<'x, 'y> {}
        fn first<'z>(value: &'z str, _: &'_ str) -> &'z str { value }
        fn descriptive<'src>(value: &'src str) -> &'src str { value }
        fn main() { 'a: { break 'a; } }
    ";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut candidates = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    let labels: Vec<_> = candidates
        .iter()
        .filter_map(|candidate| source.get(std::ops::Range::from(candidate.range)))
        .collect();
    assert_eq!(labels, ["'a", "'b", "'x", "'y", "'z"]);
}

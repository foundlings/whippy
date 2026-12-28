use ra_ap_syntax::{AstNode, Edition, SourceFile, TextSize};

#[test]
fn anchors_at_line_start_even_when_indented() {
    let source = "  //// marked\n  //// second\nfn a() {}\nfn b() { //// body\nlet _ = 0; }\n///// five\nfn c() {}\n//// separate\n/* a block comment */\nfn d() {}";
    let parsed = SourceFile::parse(source, Edition::CURRENT);
    let hits: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node, source))
        .map(|hit| hit.line_start)
        .collect();
    assert_eq!(hits, [TextSize::new(0)]);
}

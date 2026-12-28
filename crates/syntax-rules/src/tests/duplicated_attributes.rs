use crate::attribute_facts::Item;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn report_each_duplicate_entry_and_ignore_reasons() {
    let source = r#"
        #[allow(dead_code, reason = "internal")]
        #[allow(unused, reason = "internal")]
        #[allow(dead_code, dead_code, reason = "another")]
        #[rustfmt::skip]
        #[rustfmt::skip]
        fn f() {}
    "#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let mut candidates = Vec::new();
    for item in parsed
        .tree()
        .syntax()
        .descendants()
        .filter(|node| ast::Fn::can_cast(node.kind()))
        .filter_map(|node| Item::lower(&node))
    {
        super::check(item.active(|_| false), &mut candidates);
    }
    let text = candidates
        .iter()
        .filter_map(|candidate| {
            source.get(usize::from(candidate.range.start())..usize::from(candidate.range.end()))
        })
        .collect::<Vec<_>>();
    assert_eq!(text, ["dead_code", "dead_code", "#[rustfmt::skip]"]);
}

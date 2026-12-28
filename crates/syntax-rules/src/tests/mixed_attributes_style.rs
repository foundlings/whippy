use crate::attribute_facts::Item;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn match_attribute_paths_but_start_at_first_active_outer_attribute() {
    let source = r#"
        /// Earlier documentation.
        #[allow(unused)]
        fn yes() { #![allow(dead_code)] }
        #[warn(dead_code)]
        fn no() { #![allow(dead_code)] }
        #[cfg_attr(any(), allow(unused))]
        fn conditional() { #![allow(unused)] }
    "#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let items = parsed
        .tree()
        .syntax()
        .descendants()
        .filter(|node| ast::Fn::can_cast(node.kind()))
        .filter_map(|node| Item::lower(&node))
        .collect::<Vec<_>>();
    let text = items
        .iter()
        .filter_map(|item| super::check(item.first_outer, item.active(|_| false)))
        .filter_map(|candidate| {
            source.get(usize::from(candidate.range.start())..usize::from(candidate.range.end()))
        })
        .collect::<Vec<_>>();
    assert_eq!(text, ["/// Earlier documentation."]);
    assert_eq!(
        items
            .iter()
            .filter_map(|item| super::check(item.first_outer, item.active(|_| true)))
            .count(),
        2
    );
}

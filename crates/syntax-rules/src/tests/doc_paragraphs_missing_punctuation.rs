use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_paragraph_ends_and_excludes_block_introductions() {
    let parsed = SourceFile::parse(
        r"/// Text without punctuation
          ///
          /// Begin a list
          ///
          /// - One item
          ///
          /// This ending is fine! 🐈
          ///
          /// This ends in a `type`
          fn f() {}",
        Edition::CURRENT,
    );
    let tree = parsed.tree();
    let mut findings = Vec::new();
    for doc in tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::documentation::Document::lower(&node))
    {
        super::check(&super::Markup::lower(&doc), &mut findings);
    }
    let offsets: Vec<_> = findings
        .into_iter()
        .map(|hit| usize::from(hit.range.start()))
        .collect();
    assert_eq!(
        offsets,
        ["Text without punctuation", "This ends in a `type`"]
            .into_iter()
            .filter_map(|text| parsed
                .tree()
                .syntax()
                .text()
                .to_string()
                .find(text)
                .map(|start| start.saturating_add(text.len())))
            .collect::<Vec<_>>(),
    );
}

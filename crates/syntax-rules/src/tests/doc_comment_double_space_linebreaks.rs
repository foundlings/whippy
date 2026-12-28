use ra_ap_syntax::{AstNode, Edition, SourceFile, TextSize};

#[test]
fn reports_first_prose_break_outside_code() {
    let parsed = SourceFile::parse(
        concat!(
            "/// ```text\n/// disguised  \n/// break\n/// ```\n",
            "/// Inline `one  \n/// two`\n///\n/// 🌿  \n/// real  \n/// break\nfn f() {}",
        ),
        Edition::CURRENT,
    );
    let tree = parsed.tree();
    let findings: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::documentation::Document::lower(&node))
        .filter_map(|doc| super::check(&super::Markup::lower(&doc)))
        .map(|hit| hit.range.start())
        .collect();
    let source = tree.syntax().text().to_string();
    assert_eq!(
        findings,
        source
            .find("  \n/// real")
            .and_then(|start| source.get(..start))
            .map(TextSize::of)
            .into_iter()
            .collect::<Vec<_>>()
    );
}

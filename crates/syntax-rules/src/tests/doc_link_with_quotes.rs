use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn scans_plain_links_but_excludes_inline_code_and_escaped_brackets() {
    let parsed = SourceFile::parse(
        "/// ['yes'] [\"more\"] \\['escaped'] `['code']` ['shortcut'][ref]\nfn f() {}",
        Edition::CURRENT,
    );
    let tree = parsed.tree();
    let mut findings = Vec::new();
    for document in tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::documentation::Document::lower(&node))
    {
        super::check(&super::Markup::lower(&document), &mut findings);
    }
    let spans: Vec<_> = findings
        .into_iter()
        .map(|hit| tree.syntax().text().slice(hit.range).to_string())
        .collect();
    assert_eq!(spans, ["'yes'", "\"more\"", "'shortcut'"]);
}

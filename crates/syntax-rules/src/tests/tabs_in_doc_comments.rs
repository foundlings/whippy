use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn preserves_tab_runs_and_unicode_offsets() {
    let source = "/*! 猫\tひ\t\t艶 */\n/// Notes.\n#[doc = \"More\\tnotes.\"]\nfn f() {}";
    let tree = SourceFile::parse(source, Edition::CURRENT).tree();
    let mut diagnostics = Vec::new();
    for doc in tree
        .syntax()
        .descendants()
        .filter_map(ast::DocComment::cast)
    {
        super::check(&doc, &mut diagnostics);
    }
    let spans: Vec<_> = diagnostics
        .into_iter()
        .map(|hit| tree.syntax().text().slice(hit.range).to_string())
        .collect();
    assert_eq!(spans, ["\t", "\t\t"]);
    assert_eq!(source.matches('\t').count(), 3);
}

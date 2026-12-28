use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn groups_written_docs_and_decodes_empty_literals() {
    let parsed = SourceFile::parse(
        "///\nfn a() {}\n///\nfn b() { //! content\n }\n#[doc = \"\\n\"]\nfn c() {}\n/**\n *\n */\nfn d() {}\n#[doc(hidden)]\n///\nfn hidden() {}",
        Edition::CURRENT,
    );
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Document::lower(&node))
        .filter_map(|doc| super::check(&doc))
        .map(|hit| tree.syntax().text().slice(hit.range).to_string())
        .collect();
    assert_eq!(spans, ["///", "\"\\n\"", "/**\n *\n */"]);
}

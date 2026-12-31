use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn spans(source: &str) -> Vec<String> {
    let tree = SourceFile::parse(source, Edition::CURRENT).tree();
    let mut candidates = Vec::new();
    for document in tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::documentation::Document::lower(&node))
    {
        super::check(&super::Markup::lower(&document), &mut candidates);
    }
    candidates
        .into_iter()
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect()
}

#[test]
fn reports_only_http_links_split_between_adjacent_line_docs() {
    let source = "/// [scheme](https://\n/// example.invalid/path)\n\
                 /// [host](https://example\n/// .invalid/path)\n\
                 /// [intact](https://example.invalid/path)\n\
                 /// [label\n/// text](https://example.invalid/path)\n\
                 /// [not adjacent](https://\n\n/// example.invalid/path)\n\
                 fn f() {}\n\
                 // [ordinary](https://example\n// .invalid/path)\nfn g() {}";
    let observed = spans(source);
    assert_eq!(observed.len(), 2);
    assert!(observed[0].starts_with("[scheme](https://"));
    assert!(observed[1].starts_with("[host](https://example"));
}

#[test]
fn ignores_non_http_links_and_document_attributes() {
    let source = "/// [relative](crate::Thing\n/// )\n#[doc = \"[generated](https://\"]\nfn f() {}";
    assert!(spans(source).is_empty());
}

use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn spans(source: &str) -> Vec<String> {
    let tree = SourceFile::parse(source, Edition::CURRENT).tree();
    let mut candidates = Vec::new();
    for document in tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::documentation::Document::lower(&node))
    {
        super::check(&super::Markup::lower(&document), source, &mut candidates);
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
                 /// [http](http://\n/// example.invalid/path)\n\
                 /// [intact](https://example.invalid/path)\n\
                 /// [closing](https://example.invalid/path\n/// )\n\
                 /// [label\n/// text](https://example.invalid/path)\n\
                 /// [not adjacent](https://\n\n/// example.invalid/path)\n\
                 fn f() {}\n\
                 // [ordinary](https://example\n// .invalid/path)\nfn g() {}";
    let observed = spans(source);
    assert_eq!(observed.len(), 3);
    assert!(
        observed
            .first()
            .is_some_and(|span| span.starts_with("[scheme](https://"))
    );
    assert!(
        observed
            .get(1)
            .is_some_and(|span| span.starts_with("[host](https://example"))
    );
    assert!(
        observed
            .get(2)
            .is_some_and(|span| span.starts_with("[http](http://"))
    );
}

#[test]
fn reports_indented_line_doc_comments() {
    let source = "mod nested {\n    /// [indented](https://\n    /// example.invalid/path)\n    fn f() {}\n}";
    let observed = spans(source);
    assert_eq!(observed.len(), 1);
    assert!(
        observed
            .first()
            .is_some_and(|span| span.starts_with("[indented](https://"))
    );
}

#[test]
fn ignores_non_http_links_and_document_attributes() {
    let source = "/// [relative](crate::Thing\n/// )\n#[doc = \"[generated](https://\"]\nfn f() {}";
    assert!(spans(source).is_empty());
}

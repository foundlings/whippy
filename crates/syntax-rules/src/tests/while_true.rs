use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn spans_written_headers_including_labels_and_excluding_attributes() {
    let file = SourceFile::parse(
        r#"fn f() {
            #[warn(while_true)] 'outer: while ( /* c */ true ) { while true {} }
            while false {} while { true } {} while ALWAYS {} while !false {}
            while let true = cond {} while check!(true) {} syntax!(while true {});
        }"#,
        Edition::Edition2024,
    );
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|c| tree.syntax().text().slice(c.range).to_string())
        .collect();
    assert_eq!(spans, ["'outer: while ( /* c */ true )", "while true"]);
}

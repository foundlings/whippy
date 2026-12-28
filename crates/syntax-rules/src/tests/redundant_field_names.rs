use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn only_bare_matching_names_in_written_record_expressions() {
    let source = r#"
        fn example() {
            let _ = A { a: a, r#type: r#type, b: r#b };
            let _ = A { a, b: c, d: d::<u8>, e: (e), f: g::f, h: ::h };
            let A { a: a, .. } = other;
            consume!(A { a: a });
        }
    "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let fields: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(fields, ["a: a", "r#type: r#type", "b: r#b"]);
}

use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn groups_only_direct_empty_statements_even_when_separated_by_trivia() {
    let file = SourceFile::parse(
        r#"fn f() {
            let value = [0; 8];; /* c */ ;;
            fn inner() {};
            struct Item;
            if true {};
            loop { break; }
            format_args!(";;;"); syntax!(;;;);
            { ;; }
        }"#,
        Edition::Edition2024,
    );
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let mut candidates = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    let spans: Vec<_> = candidates
        .into_iter()
        .map(|c| tree.syntax().text().slice(c.range).to_string())
        .collect();
    assert_eq!(spans, ["; /* c */ ;;", ";", ";;"]);
}

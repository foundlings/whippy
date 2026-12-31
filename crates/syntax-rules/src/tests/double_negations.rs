use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn selects_only_the_innermost_written_pair() {
    let parsed = SourceFile::parse(
        "fn check(value: i32) {\n\
            let _ = --value;\n\
            let _ = ---value;\n\
            let _ = ----value;\n\
            let _ = -(-value);\n\
        }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(spans, ["--value", "--value", "--value"]);
}

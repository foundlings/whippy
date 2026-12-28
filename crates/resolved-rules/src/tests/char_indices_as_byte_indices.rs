use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn detects_index_from_character_iteration() {
    let source = "fn check(text: &str) { for (index, _) in text.chars().enumerate() { let _ = &text[index..]; } }";
    let parsed = SourceFile::parse(source, Edition::CURRENT);
    assert!(parsed.tree().syntax().descendants().any(|node| {
        ast::ForExpr::cast(node.clone())
            .is_some_and(|_| !crate::char_indices_as_byte_indices::lower(&node).is_empty())
    }));
}

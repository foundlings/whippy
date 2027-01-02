use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

fn replacement(input: &str) -> Option<String> {
    let source =
        SourceFile::parse(&format!("fn f() {{ vec!{input}; }}"), Edition::Edition2024).tree();
    source
        .syntax()
        .descendants()
        .find_map(ast::TokenTree::cast)
        .and_then(|tree| crate::forward_vec::replacement(&tree))
}

#[test]
fn rewrites_integer_lists_and_repeats() {
    assert_eq!(replacement("[1, 2]"), Some(String::from("[1, 2]")));
    assert_eq!(replacement("[3; 2]"), Some(String::from("[3; 2]")));
    assert_eq!(replacement("[4]"), Some(String::from("[4]")));
}

#[test]
fn rejects_non_literal_or_large_inputs() {
    assert_eq!(replacement("[value, 2]"), None);
    assert_eq!(replacement("[1u8, 2]"), None);
    assert_eq!(replacement("[1 + 2]"), None);
    assert_eq!(replacement("[3; 33]"), None);
    assert_eq!(
        replacement(
            "[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33]"
        ),
        None
    );
}

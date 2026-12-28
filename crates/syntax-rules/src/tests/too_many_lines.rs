use super::Function;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn counts_code_around_comments_and_skips_closure_declarations_as_sites() {
    let parsed = SourceFile::parse(
        "fn evaluate() { /* header */
            // explanation
            /* multiline
             * comment */ let calculate = || {
                1
            };
            calculate(); // trailing
        }",
        Edition::CURRENT,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let functions: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| Function::lower(&node))
        .collect();
    assert_eq!(functions.len(), 1);
    assert_eq!(
        functions
            .iter()
            .filter_map(|function| function.check(3))
            .count(),
        1
    );
    assert_eq!(
        functions
            .iter()
            .filter_map(|function| function.check(4))
            .count(),
        0
    );
}

use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use super::{check, Signature};

#[test]
fn require_a_direct_function_with_known_attributes() {
    let tree = SourceFile::parse(
        "#[expect(a)] fn f(){} #[expect(a)] mod m{} #[transform] #[expect(a)] fn g(){}",
        Edition::Edition2024,
    )
    .tree();
    let signatures: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| Signature::lower(&node))
        .collect();
    let matches = |name| {
        tree.syntax()
            .descendants()
            .filter_map(ast::Attr::cast)
            .filter_map(|attr| check(name, attr.syntax().text_range(), &signatures))
            .count()
    };
    assert_eq!(matches("clippy::too_many_arguments"), 1);
    assert_eq!(matches("clippy::all"), 0);
}

#[test]
fn documentation_before_the_expectation_is_outside_the_item_span() {
    let tree =
        SourceFile::parse("/// Converts.\n#[expect(a)] fn f(){}", Edition::Edition2024).tree();
    let signatures: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| Signature::lower(&node))
        .collect();
    assert!(
        tree.syntax()
            .descendants()
            .filter_map(ast::Attr::cast)
            .any(|attr| check(
                "clippy::too_many_arguments",
                attr.syntax().text_range(),
                &signatures
            )
            .is_some())
    );
}

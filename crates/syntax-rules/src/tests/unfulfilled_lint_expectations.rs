use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use super::{check, indexing, slice_accessor, Signature};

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

#[test]
fn recognizes_only_direct_slice_accessors_without_indexing() {
    let tree = SourceFile::parse(
        "#[expect(clippy::indexing_slicing)] fn first(items: &[u8]) { items.first(); }\n\
         #[expect(clippy::indexing_slicing)] fn get_name(items: &[u8], i: usize) { items.get(i); }\n\
         #[expect(clippy::indexing_slicing)] fn get_literal(items: &[u8]) { items.get(0); }\n\
         #[expect(clippy::indexing_slicing)] fn returned(items: &[u8]) -> Option<&u8> { items.first() }\n\
         #[expect(clippy::indexing_slicing)] fn indexed(items: &[u8], i: usize) { items[i]; }\n\
         #[expect(clippy::indexing_slicing)] fn other(items: &[u8]) { items.len(); }",
        Edition::Edition2024,
    )
    .tree();
    let accessors: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| slice_accessor(&node))
        .collect();
    assert_eq!(accessors.len(), 4);
}

#[test]
fn rejects_non_slice_and_ambiguous_function_shapes() {
    let tree = SourceFile::parse(
        "#[expect(clippy::indexing_slicing)] fn array(items: &[u8; 2]) { items.first(); }\n\
         #[expect(clippy::indexing_slicing)] fn nested(items: &[u8]) { if true { items.first(); } }\n\
         #[expect(clippy::indexing_slicing)] fn closure(items: &[u8]) { let f = || items.first(); f(); }\n\
         #[expect(clippy::indexing_slicing)] fn macro_call(items: &[u8]) { unknown!(items.first()); }\n\
         #[cfg(feature = \"maybe\")] #[expect(clippy::indexing_slicing)] fn configured(items: &[u8]) { items.first(); }\n\
         #[expect(clippy::indexing_slicing)] fn multiple(items: &[u8], other: &[u8]) { items.first(); }",
        Edition::Edition2024,
    )
    .tree();
    assert_eq!(
        tree.syntax()
            .descendants()
            .filter_map(|node| slice_accessor(&node))
            .count(),
        0
    );
}

#[test]
fn indexing_expectation_requires_matching_direct_accessor_evidence() {
    let tree = SourceFile::parse(
        "#[expect(clippy::indexing_slicing)] fn first(items: &[u8]) { items.first(); }",
        Edition::Edition2024,
    )
    .tree();
    let attribute = tree
        .syntax()
        .descendants()
        .filter_map(ast::Attr::cast)
        .find(|attr| {
            attr.syntax()
                .text()
                .to_string()
                .contains("clippy::indexing_slicing")
        })
        .map(|attr| attr.syntax().text_range());
    let accessor = tree
        .syntax()
        .descendants()
        .find_map(|node| slice_accessor(&node));
    let matching = attribute.zip(accessor).is_some_and(|(range, accessor)| {
        indexing("clippy::indexing_slicing", range, &[accessor]).is_some()
            && indexing("clippy::indexing_slicing", range, &[]).is_none()
            && indexing("clippy::all", range, &[accessor]).is_none()
    });
    assert!(
        matching,
        "recognized expectation must match only its direct accessor evidence"
    );
}

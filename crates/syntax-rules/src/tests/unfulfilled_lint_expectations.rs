use ra_ap_syntax::{Edition, SourceFile};
use super::{check, indexing, slice_accessor, Signature};

#[test]
fn recognizes_only_direct_slice_accessors_without_indexing() {
    let tree = SourceFile::parse(
        "#[expect(clippy::indexing_slicing)] fn first(items: &[u8]) { items.first(); }\n\
         #[expect(clippy::indexing_slicing)] fn get_name(items: &[u8], i: usize) { items.get(i); }\n\
         #[expect(clippy::indexing_slicing)] fn get_literal(items: &[u8]) { items.get(0); }\n\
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
    assert_eq!(accessors.len(), 3);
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
    let accessor = tree
        .syntax()
        .descendants()
        .find_map(|node| slice_accessor(&node));
    let matching = accessor.is_some_and(|range| {
        indexing("clippy::indexing_slicing", range, &[range]).is_some()
            && indexing("clippy::indexing_slicing", range, &[]).is_none()
            && indexing("clippy::all", range, &[range]).is_none()
    });
    assert!(matching, "recognized expectation must match only its direct accessor evidence");
}

#[test]
fn existing_expectation_checks_remain_unchanged() {
    let tree = SourceFile::parse("#[expect(a)] fn f(){}", Edition::Edition2024).tree();
    let signatures: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| Signature::lower(&node))
        .collect();
    let range = tree.syntax().text_range();
    assert!(check("clippy::too_many_arguments", range, &signatures).is_some());
}

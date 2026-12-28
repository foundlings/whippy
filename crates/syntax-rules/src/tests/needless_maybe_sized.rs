use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn follows_local_supertraits_with_lexical_shadowing() {
    let source = "
        trait Parent: Sized {}
        trait Child<T>: Parent {}
        fn found<T, U>(_: &T) where T: Child<U>, T: ?Sized {}
        fn separate<T: ?Sized, U: Sized>(_: &T, _: U) {}
        mod shadow {
            trait Sized {}
            fn retained<T: Sized + ?core::marker::Sized>(_: &T) {}
        }
    ";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut candidates = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    let subjects: Vec<_> = candidates
        .iter()
        .filter_map(|candidate| source.get(std::ops::Range::from(candidate.range)))
        .collect();
    assert_eq!(subjects, ["?Sized"]);
}

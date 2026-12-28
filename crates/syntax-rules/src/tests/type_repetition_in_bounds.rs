use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn keeps_bound_threshold_and_type_arguments_distinct() {
    let source = "
        fn f<T: Copy, U>() where T: Send, Vec<T>: Clone, Vec<U>: Clone, Vec<T>: Send {}
        fn g<T>() where T: Copy + Clone + Send + Sync, T: Unpin {}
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
    assert_eq!(subjects, ["T", "Vec<T>"]);
}

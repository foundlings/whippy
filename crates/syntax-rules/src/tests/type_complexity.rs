use super::Annotation;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn scores_root_annotations_and_excludes_aliases_and_trait_implementations() {
    let parsed = SourceFile::parse(
        "type Alias = Vec<((u8, u8), (u8, u8), (u8, u8))>;
        trait Worker { fn call(_: Vec<((u8, u8), (u8, u8), (u8, u8))>); }
        impl Worker for () { fn call(_: Vec<((u8, u8), (u8, u8), (u8, u8))>) {} }
        fn work() {
            let _: Vec<((u8, u8), (u8, u8), (u8, u8))>;
            let _: Vec<u8>;
        }",
        Edition::CURRENT,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let annotations: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::Type::cast)
        .filter_map(|ty| Annotation::lower(&ty))
        .collect();
    assert_eq!(annotations.len(), 3);
    assert_eq!(
        annotations
            .iter()
            .filter_map(|annotation| annotation.check(250))
            .count(),
        2
    );
    assert_eq!(
        annotations
            .iter()
            .filter_map(|annotation| annotation.check(360))
            .count(),
        0
    );
}

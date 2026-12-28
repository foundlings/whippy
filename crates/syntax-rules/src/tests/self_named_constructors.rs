use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn checks_written_syntax() {
    let source = r#"
        struct CacheMap;
        impl CacheMap { fn cache_map() -> Option<Self> { None } }
        struct Native;
        impl Native { fn native(&self) -> Self { Self } }
        trait Output { type Item; }
        struct Opaque;
        impl Output for Opaque { type Item = Self; }
        impl Opaque { fn opaque() -> impl Output<Item = Self> { Self } }
        struct Word;
        impl Word { fn word() -> u8 { 0 } }
        "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let findings = tree
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .filter(|implementation| implementation.trait_().is_none())
        .flat_map(|implementation| {
            let methods = implementation
                .assoc_item_list()
                .into_iter()
                .flat_map(|items| {
                    items.assoc_items().filter_map(|item| {
                        if let ast::AssocItem::Fn(function) = item {
                            Some(function)
                        } else {
                            None
                        }
                    })
                });
            methods
                .filter_map(|function| {
                    let name = crate::method_signature::bare_name(&implementation.self_ty()?)?;
                    check(&function, &name)
                })
                .collect::<Vec<_>>()
        })
        .count();
    assert_eq!(findings, 1);
}

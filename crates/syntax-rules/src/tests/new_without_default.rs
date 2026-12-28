use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn checks_written_syntax() {
    let source = r#"
        pub struct Cache;
        impl Cache { pub fn new() -> Self { Self } }
        #[derive(Default)] pub struct CacheWithDefault;
        impl CacheWithDefault { pub fn new() -> Self { Self } }
        pub struct Hidden;
        impl Hidden { #[doc(hidden)] pub fn new() -> Self { Self } }
        pub struct NeedsOptions;
        impl NeedsOptions { pub fn new(_: u8) -> Self { Self } }
        pub struct Manual;
        impl Default for Manual { fn default() -> Self { Self } }
        impl Manual { pub fn new() -> Self { Self } }
        "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let mut types = crate::method_types::WrittenTypes::default();
    for node in tree.syntax().descendants() {
        types.observe(&node);
    }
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
                    check(&function, &implementation, &name, &types)
                })
                .collect::<Vec<_>>()
        })
        .count();
    assert_eq!(findings, 1);
}

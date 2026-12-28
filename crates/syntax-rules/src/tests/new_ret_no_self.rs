use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn checks_written_syntax() {
    let source = r#"
        struct Counter;
        impl Counter { fn new() -> (u8, u8) { (1, 2) } }
        struct Container;
        impl Container { fn new() -> Option<Self> { Some(Self) } }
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
                    check(&function, implementation.syntax(), Some(&name), &types)
                })
                .collect::<Vec<_>>()
        })
        .count();
    assert_eq!(findings, 1);
}

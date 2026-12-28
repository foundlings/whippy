use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn checks_written_syntax() {
    let source = r#"
        pub struct NoComplement;
        impl NoComplement { pub fn len(&self) -> i32 { 0 } }
        pub struct Complete;
        impl Complete { pub async fn len(&mut self) -> Option<usize> { Some(1) } }
        impl Complete { pub fn is_empty(&self) -> Option<bool> { Some(false) } }
        pub struct Private;
        impl Private { pub fn len(&self) -> usize { 0 } fn is_empty(&self) -> bool { true } }
        pub struct WrongType;
        impl WrongType { pub fn len(&self) -> f64 { 0.0 } }
        pub struct WrongReceiver;
        impl WrongReceiver { pub fn len(&self) -> usize { 0 } pub fn is_empty(&mut self) -> bool { true } }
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
    assert_eq!(findings, 3);
}

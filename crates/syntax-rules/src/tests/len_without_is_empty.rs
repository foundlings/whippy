use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast, ast::HasName};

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

#[test]
fn checks_aliases_and_local_supertraits() {
    let source = r#"
        pub trait Empty { fn is_empty(&self) -> bool; }
        pub trait HasEmpty: Empty { fn len(&self) -> usize; }
        pub trait Unknown: remote::Trait { fn len(&self) -> usize; }
        pub trait Imported: Other { fn len(&self) -> usize; }
        pub trait Missing: Sized { fn len(&mut self) -> usize; }
        pub struct Bag;
        pub type BagAlias = Bag;
        impl BagAlias { pub fn len(&self) -> usize { 0 } }
        pub struct Clear;
        pub type ClearAlias = Clear;
        impl Clear { pub fn is_empty(&self) -> bool { true } }
        impl ClearAlias { pub fn len(&self) -> usize { 0 } }
    "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let mut types = crate::method_types::WrittenTypes::default();
    for node in tree.syntax().descendants() {
        types.observe(&node);
    }
    let traits = tree
        .syntax()
        .descendants()
        .filter_map(ast::Trait::cast)
        .filter_map(|item| super::check_trait(&item, &types))
        .count();
    assert_eq!(traits, 1);
    let findings =
        tree.syntax()
            .descendants()
            .filter_map(ast::Impl::cast)
            .filter_map(|implementation| {
                let name = crate::method_signature::bare_name(&implementation.self_ty()?)?;
                let function = implementation.assoc_item_list()?.assoc_items().find_map(
                    |item| match item {
                        ast::AssocItem::Fn(function)
                            if function.name().is_some_and(|name| name.text() == "len") =>
                        {
                            Some(function)
                        },
                        _ => None,
                    },
                )?;
                super::check(&function, &implementation, &name, &types)
            })
            .count();
    assert_eq!(findings, 1);
}

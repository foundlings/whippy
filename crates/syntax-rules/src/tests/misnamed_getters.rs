use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn checks_written_syntax() {
    let source = r#"
        struct Pair { left: u8, right: u8, absent: bool }
        impl Pair {
            fn left(&self) -> u8 { self.right }
            fn right(&self) -> u8 { self.right }
            fn absent(&self) -> u8 { self.right }
            fn left_mut(&mut self) -> &mut u8 { &mut self.right }
            fn anything(&mut self) -> &mut u8 { &mut self.right }
        }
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
    assert_eq!(findings, 2);
}

#[test]
fn checks_one_standard_deref_layer_for_getter_fields() {
    let source = r#"
        struct Base { a: u8, b: u8 }
        struct Wrapper { d: u8, inner: Base }
        impl core::ops::Deref for Wrapper {
            type Target = Base;
            fn deref(&self) -> &Self::Target { &self.inner }
        }
        impl core::ops::DerefMut for Wrapper {
            fn deref_mut(&mut self) -> &mut Self::Target { &mut self.inner }
        }
        impl Wrapper {
            fn a(&self) -> &u8 { &self.b }
            fn a_mut(&mut self) -> &mut u8 { &mut self.b }
            fn d(&self) -> &u8 { &self.b }
            fn d_mut(&mut self) -> &mut u8 { &mut self.b }
            fn b(&self) -> &u8 { &self.d }
        }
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
    assert_eq!(findings, 4);
}

#[test]
fn ignores_ambiguous_target_declarations() {
    let source = r#"
        struct Base { a: u8, b: u8 }
        struct Base { a: u8, b: u8 }
        struct Wrapper { inner: Base }
        impl core::ops::Deref for Wrapper {
            type Target = Base;
            fn deref(&self) -> &Self::Target { &self.inner }
        }
        impl Wrapper {
            fn a(&self) -> &u8 { &self.b }
        }
    "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let mut types = crate::method_types::WrittenTypes::default();
    for node in tree.syntax().descendants() {
        types.observe(&node);
    }
    let found = tree
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .find(|implementation| implementation.trait_().is_none())
        .is_some_and(|implementation| {
            implementation
                .assoc_item_list()
                .is_some_and(|items| {
                    items.assoc_items().next().is_some_and(|item| match item {
                        ast::AssocItem::Fn(function) => {
                            check(&function, &implementation, "Wrapper", &types).is_none()
                        },
                        _ => false,
                    })
                })
        });
    assert!(found);
}

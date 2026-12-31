use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

fn findings(source: &str) -> Vec<String> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let functions: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter(|function| function.async_token().is_some())
        .collect();
    super::collect(&functions)
        .into_iter()
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect()
}

#[test]
fn reports_trait_impl_methods_without_await_in_their_own_future() {
    let source = "trait Contract { async fn plain(&self); async fn nested(&self); }\n\
        struct Service;\n\
        impl Contract for Service {\n\
            async fn plain(&self) {}\n\
            async fn nested(&self) { let _future = async { std::future::ready(()).await; }; }\n\
        }\n\
        trait GenericContract { async fn number() -> u32; }\n\
        struct Wrapper<T>(std::marker::PhantomData<T>);\n\
        impl<T: Sized> GenericContract for Wrapper<T> { async fn number() -> u32 { 8 } }";
    let sites = findings(source);
    assert_eq!(sites.len(), 3);
    assert!(sites.iter().any(|site| site.starts_with("async fn plain")));
    assert!(sites.iter().any(|site| site.starts_with("async fn nested")));
    assert!(sites.iter().any(|site| site.starts_with("async fn number")));
}

#[test]
fn excludes_direct_awaits_stubs_declarations_and_inherent_methods() {
    let source = "trait Contract { async fn awaited(&self); async fn unfinished(&self); async fn pending(&self); }\n\
        struct Service;\n\
        impl Contract for Service {\n\
            async fn awaited(&self) { std::future::ready(()).await; }\n\
            async fn unfinished(&self) { todo!() }\n\
            async fn pending(&self) { unimplemented!(); }\n\
        }\n\
        impl Service { async fn inherent(&self) {} }";
    assert!(findings(source).is_empty());
}

#[test]
fn excludes_nested_function_awaits_and_unrelated_trait_impl_shapes() {
    let source = "trait Contract { async fn value(&self); }\n\
        struct Service;\n\
        impl Contract for Service {\n\
            async fn value(&self) { async fn nested() { std::future::ready(()).await; } }\n\
        }\n\
        impl Service { async fn value(&self) {} }\n\
        impl Contract for ! { async fn value(&self) { unreachable!() } }";
    let sites = findings(source);
    assert_eq!(sites.len(), 1);
    assert!(
        sites
            .first()
            .is_some_and(|site| site.starts_with("async fn value"))
    );
}

#[test]
fn compatibility_candidates_include_inherent_nonawaiting_methods() {
    let source = "struct Worker;\n\
        impl Worker {\n\
            async fn answer(&self) -> usize { 12 }\n\
            async fn nested(&self) -> usize { let _future = async { std::future::ready(13).await }; 14 }\n\
            async fn awaited(&self) -> usize { std::future::ready(15).await }\n\
            async fn unfinished(&self) -> usize { todo!() }\n\
            async fn empty(&self) {}\n\
        }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let functions: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter(|function| function.async_token().is_some())
        .collect();
    let sites = super::collect_inherent(&functions);
    assert_eq!(sites.len(), 2);
    assert!(sites.iter().any(|site| {
        tree.syntax().text().slice(site.range).to_string()
            == "async fn answer(&self) -> usize { 12 }"
    }));
    assert!(sites.iter().any(|site| {
        tree.syntax().text().slice(site.range).to_string()
            == "async fn nested(&self) -> usize { let _future = async { std::future::ready(13).await }; 14 }"
    }));
}

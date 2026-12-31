use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

fn findings(source: &str) -> Vec<String> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let functions: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter(|function| function.async_token().is_some())
        .collect();
    super::collect(tree.syntax(), &functions)
        .into_iter()
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect()
}

#[test]
fn reports_functions_without_an_own_await() {
    let source = "async fn plain() {}\n\
        async fn nested() { let _future = async { std::future::ready(()).await; }; }\n\
        struct Unit; impl Unit { async fn method(&self) {} }";
    let sites = findings(source);
    assert_eq!(sites.len(), 3);
    assert!(sites.iter().any(|site| site.starts_with("async fn plain")));
    assert!(sites.iter().any(|site| site.starts_with("async fn nested")));
    assert!(sites.iter().any(|site| site.starts_with("async fn method")));
}

#[test]
fn excludes_awaits_value_references_trait_methods_and_stubs() {
    let source = "async fn awaited() { { std::future::ready(()).await; } }\n\
        async fn referenced() {}\n\
        fn retain() { let _callback = referenced; }\n\
        trait Contract { async fn declared(); }\n\
        impl Contract for () { async fn declared() {} }\n\
        async fn unfinished() { todo!() }\n\
        async fn unimplemented_task() { unimplemented!() }\n\
        pub async fn public() {}";
    assert!(findings(source).is_empty());
}

#[test]
fn reports_direct_call_targets_and_ignores_awaits_in_nested_functions() {
    let source = "async fn called() {}\n\
        fn invoke() { let _future = called(); }\n\
        async fn outer() { async fn inner() { std::future::ready(()).await; } }";
    let sites = findings(source);
    assert_eq!(sites.len(), 2);
    assert!(sites.iter().any(|site| site.starts_with("async fn called")));
    assert!(sites.iter().any(|site| site.starts_with("async fn outer")));
}

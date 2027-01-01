use ra_ap_syntax::AstNode;
use ra_ap_syntax::{Edition, SourceFile};

fn findings(source: &str) -> Vec<String> {
    let tree = SourceFile::parse(source, Edition::CURRENT).tree();
    let mut blocks = super::Blocks::default();
    for node in tree.syntax().descendants() {
        blocks.observe(&node);
    }
    blocks
        .finish()
        .iter()
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect()
}

#[test]
fn reports_same_type_and_generic_arguments_only() {
    let source = "struct Value<T>(T);\n\
        impl Value<u8> {}\n\
        impl Value<u16> {}\n\
        impl Value<u8> {}\n\
        mod inner { struct Item; impl Item {} impl Item {} }\n\
        impl inner::Item {}";
    let sites = findings(source);
    assert_eq!(sites.len(), 3);
    assert!(sites.iter().all(|site| site.starts_with("impl ")));
}

#[test]
fn keeps_modules_bounds_and_test_partitions_separate() {
    let source = "struct Value<T>(T);\n\
        impl<T: Copy> Value<T> {}\n\
        impl<T: Clone> Value<T> {}\n\
        impl<T: Copy> Value<T> {}\n\
        #[cfg(test)] impl Value<u8> {}\n\
        #[cfg(test)] impl Value<u8> {}";
    let sites = findings(source);
    assert_eq!(sites.len(), 2);
}

#[test]
fn honors_type_and_implementation_suppressions_and_ignores_trait_impls() {
    let source = "#[allow(clippy::multiple_inherent_impl)] struct Quiet;\n\
        impl Quiet {} impl Quiet {}\n\
        struct Value;\n\
        impl Value {}\n\
        #[allow(clippy::multiple_inherent_impl)] impl Value {}\n\
        impl Value {}\n\
        trait Marker {}\n\
        impl Marker for Value {}";
    let sites = findings(source);
    assert_eq!(sites.len(), 1);
}

#[test]
fn counts_only_active_blocks_and_exact_suppressions() {
    for attr in [
        "allow(clippy::all)",
        "allow(dead_code, reason = \"multiple_inherent_impl\")",
    ] {
        let source = format!("struct A; #[{attr}] impl A {{}} impl A {{}}");
        assert_eq!(findings(&source).len(), 1);
    }
    assert!(findings("struct A; #[cfg(any())] impl A {} impl A {}").is_empty());
}

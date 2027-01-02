use super::{Functions, Spellings};
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn names(source: &str) -> Vec<&str> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut functions = Functions::default();
    for node in tree.syntax().descendants() {
        functions.observe(&node);
    }
    functions
        .finish(&Spellings::new(source))
        .into_iter()
        .filter_map(|range| source.get(usize::from(range.start())..usize::from(range.end())))
        .collect()
}

#[test]
fn private_unmentioned_functions_require_a_reachable_owner() {
    let source = "fn unused() {} fn r#async() {} pub fn external() {fn local(){}} fn dead() {fn hidden(){}} fn main() { fn nested() {} }";
    assert_eq!(
        names(source),
        ["unused", "r#async", "local", "dead", "nested"]
    );
}

#[test]
fn avoid_incomplete_and_indirectly_referenced_declarations() {
    for source in [
        "fn _x() {} fn main() {}",
        "fn x() {} pub fn give() -> fn() { x }",
        "fn recurse() { recurse(); }",
        "fn x() {} mod more;",
        "fn x() {} macro_rules! invoke { () => {} }",
        "fn x() {} fn main(){ println!(include_str!(\"file\")); }",
        "#[cfg_attr(flag, test)] fn x() {}",
        "#[test] fn x() {}",
        "#[unsafe(no_mangle)] fn x() {}",
        "impl X { fn x() {} }",
    ] {
        assert!(names(source).is_empty(), "{source}");
    }
}

#[test]
fn method_names_do_not_keep_private_free_functions_live() {
    for source in [
        "fn first(values: &[u8]) -> Option<&u8> { values.first() }",
        "fn first(values: &[u8]) -> Option<&u8> { values.first(); values.first() }",
    ] {
        assert_eq!(names(source), ["first"], "{source}");
    }

    for source in [
        "fn first(values: &[u8]) -> Option<&u8> { values.first(); first(values) }",
        "fn first(values: &[u8]) -> Option<&u8> { values.first(); let callback = first; values.first() }",
    ] {
        assert!(names(source).is_empty(), "{source}");
    }
}

use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_vec_pop_unwrap_loop() {
    let parsed = SourceFile::parse(
        "fn f(values: Vec<u8>) { while !values.is_empty() { let item = values.pop().unwrap(); consume(item); } } fn consume(_: u8) {}",
        Edition::Edition2024,
    );
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 1);
}

#[test]
fn skips_pop_from_different_receiver() {
    let parsed = SourceFile::parse(
        "fn f(values: Vec<u8>, other: Vec<u8>) { while !values.is_empty() { let item = other.pop().unwrap(); consume(item); } } fn consume(_: u8) {}",
        Edition::Edition2024,
    );
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 0);
}

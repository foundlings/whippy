use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_pure_value_and_quiets_calls() {
    let parsed = SourceFile::parse(
        "fn f() { 1; side_effect(); } fn side_effect() {}",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let constructors = crate::discarded_expression::Constructors::default();
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| crate::discarded_expression::Discard::lower(&node, &constructors))
        .filter_map(|value| super::check(&value))
        .collect();
    assert_eq!(found.len(), 1);
}

#[test]
fn reports_primitive_union_literals_and_quiets_effects_shadowing_and_drop() {
    let parsed = SourceFile::parse(
        "union Bits { unsigned: u32, signed: i32, fraction: f64 } fn read() -> u32 { 3 } fn f() { Bits { unsigned: 42 }; Bits { signed: -1 }; Bits { fraction: 1.5 }; Bits { unsigned: read() }; { struct Bits { unsigned: u32 } Bits { unsigned: 5 }; } } union HasDrop { value: u8, other: f64 } impl Drop for HasDrop { fn drop(&mut self) {} } fn g() { HasDrop { value: 1 }; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let constructors = crate::discarded_expression::Constructors::default();
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| crate::discarded_expression::Discard::lower(&node, &constructors))
        .filter_map(|value| super::check(&value))
        .collect();
    assert_eq!(found.len(), 3);
}

#[test]
fn local_struct_literal_still_satisfies_expectation() {
    let parsed = SourceFile::parse(
        "struct Data { number: u8 } fn f() { struct Data { flag: bool } Data { flag: true }; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let constructors = crate::discarded_expression::Constructors::default();
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| crate::discarded_expression::Discard::lower(&node, &constructors))
        .filter_map(|value| super::check(&value))
        .count();
    assert_eq!(found, 1);
}

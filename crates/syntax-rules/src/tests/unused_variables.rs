use ra_ap_syntax::ast::HasName;
use super::Parameter;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

fn lower(text: &str) -> Vec<Parameter> {
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let mut parameters = Vec::new();
    for node in tree.syntax().descendants() {
        Parameter::collect(&node, text, &mut parameters);
    }
    parameters
}

#[test]
fn names_require_proof_even_for_empty_bodies() -> Result<(), Box<dyn std::error::Error>> {
    let params = lower("fn f(r#type: u8, keep: u8, _quiet: u8, _: u8) { /* type */ show(keep); }");
    let [one] = params.as_slice() else {
        return Err("one absent name".into());
    };
    assert!(one.check(&Facts::default()).is_none());
    for bound in [false, true] {
        let facts = [Fact {
            ask: one.ask(),
            answer: Answer::Holds(bound),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        assert_eq!(one.check(&facts).is_some(), bound);
    }
    Ok(())
}

#[test]
fn beware_implicit_reads_and_transformed_or_nested_bindings() {
    for source in [
        r#"fn f(x: u8) { println!("{x}"); }"#,
        "fn f(r#type: u8) { consume(r#type); }",
        "fn f(x: u8) { let x = 1; }",
        "fn f(K: u8) { consume(K); }",
        "#[transform] fn f(x: u8) {}",
        "fn f(#[cfg(any())] x: u8) {}",
        "fn f((x, y): (u8,u8), ref s: S, mut m: M) {}",
        "impl S { fn f(x: u8) {} }",
        "fn f() { fn inner(x: u8) {} }",
        "#[expect(unused_variables)] fn f(x: u8) -> u8 { let z = 0; x }",
    ] {
        assert!(lower(source).is_empty(), "{source}");
    }
}

#[test]
fn local_integer_bindings_are_collected_only_when_syntactically_absent()
-> Result<(), Box<dyn std::error::Error>> {
    use super::locals;
    use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

    let source = "fn f() { let unused = 7; let used = 8; consume(used); let _quiet = 9; }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let function = tree
        .syntax()
        .descendants()
        .find_map(ast::Fn::cast)
        .ok_or("function syntax")?;
    let mut function_cache = std::collections::BTreeMap::new();
    let found = locals(function.syntax(), &mut function_cache);
    assert_eq!(found.len(), 1);
    let range = *found.first().ok_or("local range")?;
    assert_eq!(
        source.get(usize::from(range.start())..usize::from(range.end())),
        Some("unused")
    );
    Ok(())
}

#[test]
fn local_scan_rejects_shadowing_capture_macro_and_conditional_bindings()
-> Result<(), Box<dyn std::error::Error>> {
    use super::locals;
    use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

    for source in [
        "fn f() { let value = 1; let value = 2; }",
        "fn f() { let value = 1; let capture = || value; }",
        "fn f() { let value = 1; dbg!(value); }",
        "fn f() { #[cfg(any())] let value = 1; }",
        "fn f() { #[cfg_attr(any(), allow(dead_code))] let value = 1; }",
        "#[cfg(any())] fn f() { let value = 1; }",
    ] {
        let tree = SourceFile::parse(source, Edition::Edition2024).tree();
        let function = tree
            .syntax()
            .descendants()
            .find_map(ast::Fn::cast)
            .ok_or("function syntax")?;
        let mut function_cache = std::collections::BTreeMap::new();
        assert!(
            locals(function.syntax(), &mut function_cache).is_empty(),
            "{source}"
        );
    }
    Ok(())
}

#[test]
fn local_scan_is_scoped_to_each_function_and_integer_initializers()
-> Result<(), Box<dyn std::error::Error>> {
    use super::locals;
    use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

    let source =
        "fn first() { let same = 1; let computed = 1 + 2; } fn second() { consume(same); }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut function_cache = std::collections::BTreeMap::new();
    let found = tree
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .flat_map(|function| locals(function.syntax(), &mut function_cache))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    let range = *found.first().ok_or("local range")?;
    assert_eq!(
        source.get(usize::from(range.start())..usize::from(range.end())),
        Some("same")
    );
    Ok(())
}

#[test]
fn local_scan_collects_unused_bindings_from_local_free_function_calls()
-> Result<(), Box<dyn std::error::Error>> {
    use super::locals;
    use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

    let source = "fn byte() -> u8 { 7 } fn f() { let unused = byte(); }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let function = tree
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .find(|function| function.name().is_some_and(|name| name.text() == "f"))
        .ok_or("function syntax")?;
    let mut function_cache = std::collections::BTreeMap::new();
    let found = locals(function.syntax(), &mut function_cache);
    assert_eq!(found.len(), 1);
    let range = *found.first().ok_or("local range")?;
    assert_eq!(
        source.get(usize::from(range.start())..usize::from(range.end())),
        Some("unused")
    );
    Ok(())
}

#[test]
fn local_scan_rejects_non_free_or_non_u8_calls() -> Result<(), Box<dyn std::error::Error>> {
    use super::locals;
    use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

    for source in [
        "fn byte() -> u8 { 7 } fn f() { fn byte() -> u16 { 9 } let unused = byte(); }",
        "fn byte() -> u16 { 7 } fn f() { let unused = byte(); }",
        "struct Byte; impl Byte { fn byte(&self) -> u8 { 7 } } fn f(value: Byte) { let unused = value.byte(); }",
        "mod nested { fn byte() -> u8 { 7 } } fn f() { let unused = nested::byte(); }",
        "fn byte() -> u8 { 7 } fn f() { let byte = || 7; let unused = byte(); }",
        "fn byte() -> u8 { 7 } fn f() { let byte = 7; let unused = byte(); }",
    ] {
        let tree = SourceFile::parse(source, Edition::Edition2024).tree();
        let function = tree
            .syntax()
            .descendants()
            .filter_map(ast::Fn::cast)
            .find(|function| function.name().is_some_and(|name| name.text() == "f"))
            .ok_or("function syntax")?;
        let mut function_cache = std::collections::BTreeMap::new();
        assert!(
            locals(function.syntax(), &mut function_cache).is_empty(),
            "{source}"
        );
    }
    Ok(())
}

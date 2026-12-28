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

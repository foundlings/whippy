use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

fn lowers(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| super::Binding::lower(&node).is_some())
}

fn checks(source: &str, answer: Type) -> bool {
    let file = SourceFile::parse(source, Edition::Edition2024);
    let site = file
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::Binding::lower(&node));
    let Some(site) = site else {
        return false;
    };
    let facts = site.questions().map(|ask| Fact {
        ask,
        answer: Answer::Type(answer.clone()),
        provenance: Provenance::Source,
    });
    site.check(&Facts::from_iter(facts)).is_some()
}

#[test]
fn distinguishes_supported_shapes() {
    assert!(lowers(
        "fn sample() { let out = if let Some(item) = input { item } else { return; }; }"
    ));
    assert!(!lowers(
        "fn sample() { let out = if let Some(item) = input { other } else { return; }; }"
    ));
}

#[test]
fn accepts_nested_diverging_fallbacks() {
    for fallback in [
        "if b { return } else { panic!() }",
        "if panic!() {}",
        "match panic!() { _ => {} }",
        "if b { return } else if c { return } else { panic!() }",
        "match b { true => return, false => panic!() }",
    ] {
        let source = format!(
            "fn sample(value: Option<u32>, b: bool, c: bool) {{ let out = if let Some(item) = value {{ item }} else {{ {fallback} }}; }}"
        );
        assert!(
            checks(&source, Type::Never),
            "fallback was not accepted: {fallback}"
        );
    }
}

#[test]
fn rejects_returning_or_deferred_nested_fallbacks() {
    assert!(!checks(
        "fn sample(value: Option<u32>, b: bool) { let out = if let Some(item) = value { item } else { if b { return } else { 3 } }; }",
        Type::Integer("i32".to_owned())
    ));
    assert!(!checks(
        "fn sample(value: Option<u32>) { let out = if let Some(item) = value { item } else { let _ = || panic!(); 4 }; }",
        Type::Integer("i32".to_owned())
    ));
}

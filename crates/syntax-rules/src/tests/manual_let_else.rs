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

fn checks_selective(source: &str, never_snippets: &[&str]) -> bool {
    let file = SourceFile::parse(source, Edition::Edition2024);
    let site = file
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::Binding::lower(&node));
    let Some(site) = site else {
        return false;
    };
    let facts = site.questions().map(|ask| {
        let expression = source.get(ask.span.start as usize..ask.span.end as usize);
        let answer = if expression.is_some_and(|text| never_snippets.contains(&text)) {
            Type::Never
        } else {
            Type::Integer("i32".to_owned())
        };
        Fact {
            ask,
            answer: Answer::Type(answer),
            provenance: Provenance::Source,
        }
    });
    site.check(&Facts::from_iter(facts)).is_some()
}

#[test]
fn accepts_any_direct_never_statement_after_normal_statements() {
    let source = "fn ordinary() {} fn diverge() -> ! { unreachable!() } fn sample(value: Option<u32>) { let out = if let Some(item) = value { item } else { ordinary(); diverge(); 4 }; }";
    assert!(checks_selective(source, &["diverge()"]));
    assert!(!checks_selective(source, &[]));
}

#[test]
fn accepts_direct_never_statements_before_loop_breaks() {
    for fallback in [
        "loop { panic!(); break (); }",
        "'outer: loop { panic!(); loop { break 'outer (); } }",
    ] {
        let source = format!(
            "fn sample(value: Option<u32>) {{ let out = if let Some(item) = value {{ item }} else {{ {fallback} }}; }}"
        );
        assert!(
            checks_selective(&source, &["panic!()"]),
            "direct panic before loop exit was not accepted: {fallback}"
        );
    }
}

#[test]
fn rejects_never_statements_after_break_and_deferred_or_conditional_calls() {
    for fallback in [
        "loop { break (); panic!(); }",
        "let deferred = || panic!(); 4",
        "if condition { panic!(); }; 4",
    ] {
        let source = format!(
            "fn sample(value: Option<u32>, condition: bool) {{ let out = if let Some(item) = value {{ item }} else {{ {fallback} }}; }}"
        );
        assert!(
            !checks_selective(&source, &["panic!()"]),
            "excluded control shape was accepted: {fallback}"
        );
    }
}

#[test]
fn preserves_diverging_tail_after_normal_statement() {
    assert!(checks_selective(
        "fn sample() { let v = if let Some(n) = x { n } else { ordinary(); return }; }",
        &[]
    ));
}

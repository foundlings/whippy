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
        let expression = source.get(
            usize::from(ra_ap_syntax::TextSize::from(ask.span.start))
                ..usize::from(ra_ap_syntax::TextSize::from(ask.span.end)),
        );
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

#[test]
fn lowers_discarded_result_matches_with_diverging_fallbacks() {
    for fallback in ["unsafe { unreachable_unchecked() }", "'fail: { panic!() }"] {
        let source = format!(
            "fn sample(value: Result<i32, Error>) {{ _ = match value {{ Ok(x) => x, Err(_) => {fallback} }}; }}"
        );
        let file = SourceFile::parse(&source, Edition::Edition2024);
        assert!(file.errors().is_empty());
        let sites = file
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| super::Binding::lower(&node))
            .collect::<Vec<_>>();
        assert_eq!(sites.len(), 1, "did not lower: {fallback}");
        let [site] = sites.as_slice() else {
            return;
        };
        assert!(site.questions().any(|ask| {
            source.get(
                usize::from(ra_ap_syntax::TextSize::from(ask.span.start))
                    ..usize::from(ra_ap_syntax::TextSize::from(ask.span.end)),
            ) == Some("Ok(x)")
        }));
        let facts = site.questions().map(|ask| Fact {
            ask,
            answer: if matches!(ask.want, whippy_evidence::Want::StandardVariant(_)) {
                Answer::Holds(true)
            } else {
                assert_eq!(ask.want, whippy_evidence::Want::Type);
                Answer::Type(Type::Never)
            },
            provenance: Provenance::Source,
        });
        let candidate = site.check(&Facts::from_iter(facts));
        assert!(candidate.is_some());
        assert_eq!(candidate.map(|candidate| candidate.range), Some(site.range));
        assert!(
            source
                .get(usize::from(site.range.start())..usize::from(site.range.end()))
                .is_some_and(|text| text.starts_with("_ = match ") && text.ends_with('}'))
        );
    }
}

#[test]
fn rejects_non_identity_or_non_result_discarded_matches() {
    for source in [
        "fn f(value: Result<i32, E>) { _ = match value { Ok(x) => 1, Err(_) => panic!() }; }",
        "fn f(value: Result<i32, E>) { _ = match value { Ok(x) => x, Err(_) if ready() => panic!(), Err(_) => panic!() }; }",
        "fn f(value: Result<i32, E>) { _ = match value { Ok(x) => x, Err(_) => 'fail: { break 'fail 0; panic!() } }; }",
    ] {
        let file = SourceFile::parse(source, Edition::Edition2024);
        assert!(file.errors().is_empty(), "invalid test source: {source}");
        let site = file
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| super::Binding::lower(&node))
            .next();
        if source.contains("if ready()") {
            assert!(site.is_none(), "guarded match was accepted: {source}");
            continue;
        }
        let Some(site) = site else {
            assert!(source.contains("=> 1"), "unexpected missing site: {source}");
            continue;
        };
        let facts = site.questions().map(|ask| Fact {
            ask,
            answer: if matches!(ask.want, whippy_evidence::Want::StandardVariant(_)) {
                Answer::Holds(true)
            } else {
                assert_eq!(ask.want, whippy_evidence::Want::Type);
                Answer::Type(Type::Integer("i32".to_owned()))
            },
            provenance: Provenance::Source,
        });
        assert!(
            site.check(&Facts::from_iter(facts)).is_none(),
            "accepted nondiverging fallback: {source}"
        );
    }
}

#[test]
fn custom_ok_and_err_names_need_standard_result_variant_evidence() {
    let source = "enum Custom { Ok(i32), Err(()) } fn f(value: Custom) { _ = match value { Ok(x) => x, Err(_) => panic!() }; }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let site = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Binding::lower(&node))
        .next();
    assert!(
        site.is_some(),
        "custom variant names should lower for semantic checking"
    );
    let Some(site) = site else {
        return;
    };
    let facts = site.questions().map(|ask| Fact {
        ask,
        answer: if matches!(ask.want, whippy_evidence::Want::StandardVariant(_)) {
            Answer::Holds(false)
        } else {
            assert_eq!(ask.want, whippy_evidence::Want::Type);
            Answer::Type(Type::Never)
        },
        provenance: Provenance::Source,
    });
    assert!(site.check(&Facts::from_iter(facts)).is_none());
}

#[test]
fn constant_unit_arm_is_not_a_bound_payload() {
    let tree = SourceFile::parse(
        "fn f(r: Result<(), ()>) { _ = match r { Ok(()) => (), Err(_) => panic!() }; }",
        Edition::Edition2024,
    );
    assert!(tree.errors().is_empty());
    assert!(
        !tree
            .tree()
            .syntax()
            .descendants()
            .any(|node| super::Binding::lower(&node).is_some())
    );
}

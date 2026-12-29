use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowers(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| super::Test::lower(&node).is_some())
}

#[test]
fn distinguishes_supported_shapes() {
    assert!(lowers("fn sample() { if let Ok(_) = input {} }"));
    assert!(!lowers("fn sample() { if let Ok(5) = input {} }"));
}

#[test]
fn recognizes_only_single_direct_matches_patterns_and_ordinary_guards() {
    assert!(lowers(
        "fn sample(x: Option<i32>) { let _ = matches!(x, Some(_)); }"
    ));
    assert!(lowers(
        "fn sample(x: Option<i32>, yes: bool) { let _ = matches!(x, None if yes); }"
    ));
    assert!(lowers("fn sample(x: bool) { let _ = matches!(x, false); }"));
    assert!(!lowers(
        "fn sample(x: Option<i32>) { let _ = matches!(x, Some(5)); }"
    ));
    assert!(!lowers(
        "fn sample(x: Option<i32>) { let _ = matches!(x, Some(_) | None); }"
    ));
    assert!(!lowers(
        "fn sample(x: Option<i32>) { let _ = matches!(x, None if let Some(y) = x && y > 0); }"
    ));
}

#[test]
fn macro_candidate_ranges_cover_complete_invocations_for_each_control_shape() {
    use whippy_evidence::{Answer, Fact, Facts, Provenance};

    for source in [
        "fn sample(value: bool) { matches!(value, true); }",
        "fn sample(value: Option<i32>) { matches!(value, Some(_)); }",
        "fn sample(value: Result<i32, i32>) { matches!(value, Err(_)); }",
        "fn sample(value: std::task::Poll<i32>) { matches!(value, Ready(_)); }",
        "fn sample(value: std::net::IpAddr) { matches!(value, V4(_)); }",
        "fn sample(value: Option<i32>, guard: bool) { matches!(value, None if guard); }",
        "fn sample(pointer: *const Option<i32>) { unsafe { matches!(*pointer, None); } }",
    ] {
        let tree = SourceFile::parse(source, Edition::Edition2024).tree();
        let call = tree
            .syntax()
            .descendants()
            .find_map(ra_ap_syntax::ast::MacroCall::cast);
        let site = tree
            .syntax()
            .descendants()
            .find_map(|node| super::Test::lower(&node));
        assert!(call.is_some(), "macro invocation should parse");
        assert!(site.is_some(), "direct matches! should lower");
        let Some(call) = call else { return };
        let Some(site) = site else { return };
        let question = site.questions().next();
        assert!(
            question.is_some(),
            "macro site should request typed evidence"
        );
        let Some(question) = question else { return };
        let facts: Facts = [Fact {
            ask: question,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        let candidate = site.check(&facts);
        assert!(
            candidate.is_some(),
            "typed macro site should produce a candidate"
        );
        let Some(candidate) = candidate else { return };
        assert_eq!(call.syntax().text_range(), candidate.range);
    }
}

#[test]
fn macro_sites_require_typed_builtin_pattern_evidence() {
    use whippy_evidence::{Answer, Fact, Facts, Provenance};

    let source = "fn sample(x: Option<i32>) { let _ = matches!(x, Some(_)); }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Test::lower(&node));
    assert!(site.is_some(), "direct matches! pattern should lower");
    let Some(site) = site else { return };
    let question = site.questions().next();
    assert!(
        question.is_some(),
        "direct matches! pattern should request typed evidence"
    );
    let Some(question) = question else { return };
    let facts: Facts = [Fact {
        ask: question,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());
    assert!(site.check(&Facts::default()).is_none());
}

use super::lower;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_only_supported_shapes() {
    for (expression, count) in [
        ("!!a", 1_usize),
        ("!(!a && b)", 1),
        ("a && true", 1),
        ("!(x == y)", 1),
        ("!a == b", 1),
        ("!a && !b", 0),
        ("a && b && a", 1),
        ("a && false", 0),
        ("!(a && b)", 0),
        ("!!next()", 0),
    ] {
        let source = format!("fn f() {{ let _ = {expression}; }}");
        let observed = SourceFile::parse(&source, Edition::Edition2024)
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| lower(&node))
            .count();
        assert_eq!(observed, count, "{expression}");
    }
}

#[test]
fn predicate_questions_preserve_version_precedence_and_reject_unknown_answers() {
    use whippy_evidence::{Facts, Want};
    let source = r#"
        fn ordinary(x: Option<u8>) { let _ = !x.is_some_and(|v| v > 0); }
        #[clippy::msrv = "1.81"]
        fn old(x: Option<u8>) { let _ = !x.is_some_and(|v| v > 0); }
        #[clippy::msrv = "1.82"]
        fn local(x: Option<u8>) { let _ = !x.is_none_or(|v| v < 1); }
        fn plain(x: Option<u8>) { assert!(!x.is_some()); }
    "#;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
    for site in &sites {
        assert!(
            site.asks()
                .map(|ask| ask.want)
                .eq([Want::NegatablePredicate])
        );
        assert!(site.check(&Facts::default()).is_none());
    }
    let allowed = |config, manifest| {
        sites
            .iter()
            .map(|site| site.supported(config, manifest))
            .collect::<Vec<_>>()
    };
    assert_eq!(allowed(None, Some((1, 81))), [false, true, true]);
    assert_eq!(allowed(Some("1.82"), Some((1, 81))), [true, true, true]);
    assert_eq!(allowed(Some("1.81"), Some((1, 82))), [false, true, true]);
    assert_eq!(allowed(Some("bad"), None), [false, true, true]);
}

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
        ("!(a.is_some() && !c)", 1),
        ("!(a.is_some() || !c)", 1),
        ("!(a.is_some() && c)", 0),
        ("!(a.is_some() && !next())", 0),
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
fn negated_predicate_pairs_require_boolean_evidence() -> Result<(), &'static str> {
    use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};
    let tree = SourceFile::parse(
        "fn f(a: Option<u8>, c: bool) { let _ = !(a.is_some() && !c); }",
        Edition::Edition2024,
    )
    .tree();
    let site = tree
        .syntax()
        .descendants()
        .filter_map(|node| lower(&node))
        .next();
    let site = site.ok_or("missing pair")?;
    let asks = site.asks().collect::<Vec<_>>();
    assert_eq!(
        asks.iter().map(|ask| ask.want).collect::<Vec<_>>(),
        [Want::Boolean, Want::Boolean, Want::NegatablePredicate,]
    );
    assert!(site.check(&Facts::default()).is_none());
    let facts = asks
        .into_iter()
        .map(|ask| Fact {
            ask,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        })
        .collect::<Facts>();
    assert_eq!(site.inversion(&facts), Some("a.is_none() || c"));
    let custom = site
        .asks()
        .map(|ask| Fact {
            ask,
            answer: Answer::Holds(ask.want != Want::NegatablePredicate),
            provenance: Provenance::Source,
        })
        .collect::<Facts>();
    assert_eq!(site.inversion(&custom), Some("!a.is_some() || c"));
    assert!(site.check(&custom).is_some());
    Ok(())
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

#[test]
fn negated_integer_cast_comparisons_require_matching_integer_types() -> Result<(), &'static str> {
    use whippy_evidence::{Answer, Fact, Facts, Provenance, Type, Want};

    let tree = SourceFile::parse(
        "fn f(a: u32, b: u64, c: f64) { let _ = !(a as u64 >= b); let _ = !((a as u64) >= b); let _ = !(a as u64 <= b); let _ = !(a as f64 >= c); }",
        Edition::Edition2024,
    )
    .tree();
    let sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 4);
    for site in &sites[..3] {
        assert_eq!(
            site.asks().map(|ask| ask.want).collect::<Vec<_>>(),
            [Want::Type, Want::Boolean, Want::Type]
        );
        assert!(site.check(&Facts::default()).is_none());
        let facts = site
            .asks()
            .map(|ask| Fact {
                ask,
                answer: match ask.want {
                    Want::Type => Answer::Type(Type::Integer("u64".into())),
                    Want::Boolean => Answer::Holds(true),
                    _ => Answer::Holds(false),
                },
                provenance: Provenance::Source,
            })
            .collect::<Facts>();
        assert!(site.check(&facts).is_some());
        let mismatched = site
            .asks()
            .enumerate()
            .map(|(index, ask)| Fact {
                ask,
                answer: match (index, ask.want) {
                    (0, Want::Type) => Answer::Type(Type::Integer("u64".into())),
                    (1, Want::Boolean) => Answer::Holds(true),
                    (2, Want::Type) => Answer::Type(Type::Integer("u32".into())),
                    _ => Answer::Holds(false),
                },
                provenance: Provenance::Source,
            })
            .collect::<Facts>();
        assert!(site.check(&mismatched).is_none());
    }
    let float = sites.get(3).ok_or("missing float-cast comparison")?;
    let float_facts = float
        .asks()
        .map(|ask| Fact {
            ask,
            answer: match ask.want {
                Want::Type => Answer::Type(Type::Float("f64".into())),
                Want::Boolean => Answer::Holds(true),
                _ => Answer::Holds(false),
            },
            provenance: Provenance::Source,
        })
        .collect::<Facts>();
    assert!(float.check(&float_facts).is_none());
    Ok(())
}

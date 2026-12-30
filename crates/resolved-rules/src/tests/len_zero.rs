use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Facts;

fn written(text: &str) -> Option<String> {
    let tree = SourceFile::parse(&format!("fn test() {{ {text} }}"), Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))?;
    assert!(site.check(&Facts::default(), None, None).is_none());
    Some(tree.syntax().text().slice(site.range).to_string())
}

#[test]
fn recognizes_only_the_written_candidate_shape() {
    assert_eq!(
        written("let _ = items.len() >= 1;").as_deref(),
        Some("items.len() >= 1")
    );
    assert!(written("let _ = items.len() < 0;").is_none());
}

#[test]
fn requires_both_method_and_macro_evidence() {
    use whippy_evidence::{Answer, Fact, Provenance};
    let parsed = SourceFile::parse(
        "fn f(){ let _ = (zero!() < items.len()).then_some(4); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|n| Site::lower(&n))
        .collect();
    assert_eq!(sites.len(), 1);
    for site in sites {
        let facts = |count| {
            Facts::from_iter(site.asks(None, None).take(count).map(|ask| Fact {
                ask,
                provenance: Provenance::Source,
                answer: Answer::Holds(true),
            }))
        };
        assert_eq!(site.asks(None, None).count(), 2);
        assert!(site.check(&facts(1), None, None).is_none());
        let candidate = site.check(&facts(2), None, None);
        assert_eq!(
            candidate.map(|c| c.message),
            Some("length comparison to zero")
        );
        assert!(matches!(site.edit,super::Edit::Machine(ref s) if s=="!items.is_empty()"));
    }
}

#[test]
fn separates_range_version_queries_and_preserves_parentheses() {
    let parsed = SourceFile::parse("fn f(){ let _ = (0..9).len() < 1; }", Edition::Edition2024);
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|n| Site::lower(&n))
        .collect();
    assert_eq!(sites.len(), 1);
    for site in sites {
        assert_ne!(
            site.asks(None, Some((1, 46))).next(),
            site.asks(None, Some((1, 47))).next()
        );
        assert_eq!(
            site.asks(Some("1.47"), Some((1, 46))).next(),
            site.asks(None, Some((1, 47))).next()
        );
        assert!(matches!(site.edit,super::Edit::Review(ref s) if s=="(0..9).is_empty()"));
    }
}

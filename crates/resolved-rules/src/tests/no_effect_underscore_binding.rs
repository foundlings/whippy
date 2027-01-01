use super::Site;
use ra_ap_syntax::AstNode;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn sites(source: &str) -> Vec<Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

#[test]
fn lowers_only_simple_underscore_let_bindings_and_targets_the_name() {
    let source = r#"
struct Record { field: u8 }
fn f() {
    let _literal = 1;
    let _closure = || println!("deferred");
    let _record = Record { field: 2 };
    let _index = [1, 2, 3][1];
    let ordinary = 5;
    let __excluded = 6;
    let _ = 7;
}
"#;
    let sites = sites(source);
    assert_eq!(sites.len(), 4);
    for (site, expected) in sites
        .iter()
        .zip(["_literal", "_closure", "_record", "_index"])
    {
        let range = site.range;
        assert_eq!(
            source.get(usize::from(range.start())..usize::from(range.end())),
            Some(expected)
        );
        assert_eq!(site.ask().want, Want::UnusedInertBinding);
    }
}

#[test]
fn reports_only_when_worker_proves_the_binding_is_inert_and_unused() {
    let source = "fn f() { let _value = 1; }";
    let sites = sites(source);
    let Some(site) = sites.first() else {
        assert_eq!(sites.len(), 1);
        return;
    };
    let ask = site.ask();
    let facts: Facts = vec![Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());
}

#[test]
fn unresolved_or_negative_worker_evidence_does_not_report() {
    let source = "fn f() { let _value = 1; }";
    let sites = sites(source);
    let Some(site) = sites.first() else {
        assert_eq!(sites.len(), 1);
        return;
    };
    let empty: Facts = Vec::new().into_iter().collect();
    assert!(site.check(&empty).is_none());
    let ask = site.ask();
    let facts: Facts = vec![Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Holds(false),
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_none());
}

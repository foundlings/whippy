use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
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
fn lowers_empty_literal_joins_and_replaces_the_collect_through_join_range() {
    let source = "fn f() { let _ = values.map(String::from).collect::<Vec<String>>().join(\"\"); let _ = values.collect::<Vec<_>>().join(r\"\"); }";
    let sites = sites(source);
    assert_eq!(sites.len(), 2);
    for site in &sites {
        let range = site.range;
        assert!(
            source
                .get(usize::from(range.start())..usize::from(range.end()))
                .is_some_and(
                    |text| text.starts_with("collect") && text.ends_with("join(r\"\")")
                        || text.starts_with("collect") && text.ends_with("join(\"\")")
                )
        );
        assert!(site.check(&Facts::default()).is_none());
        let ask = site.ask();
        assert_eq!(ask.want, Want::JoinedStrings);
        let facts: Facts = [Fact {
            ask,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        assert!(site.check(&facts).is_some_and(|(candidate, edit)| {
            candidate.range == range
                && edit.range == range
                && edit.replacement == "collect::<String>()"
        }));
    }
}

#[test]
fn rejects_nonempty_separator_and_standalone_join() {
    assert!(sites("fn f() { let _ = values.collect::<Vec<String>>().join(\",\"); }").is_empty());
    assert!(sites("fn f() { let _ = values.join(\"\"); }").is_empty());
}

#[test]
fn rejects_borrowed_string_elements_at_semantic_check() {
    let source = "fn f() { let _ = values.collect::<Vec<&str>>().join(\"\"); }";
    let found = sites(source);
    assert_eq!(found.len(), 1);
    assert!(found.first().is_some_and(|site| {
        let facts: Facts = [Fact {
            ask: site.ask(),
            answer: Answer::Holds(false),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        site.check(&facts).is_none()
    }));
}

use super::{LINT, Site};
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn sites(source: &str) -> Vec<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

#[test]
fn lowers_ref_bindings_and_records_the_pattern_and_use_edits() {
    let source = "fn inspect(value: Option<&i32>, pair: &&i32) { if let Some(ref item) = value { let _: &&i32 = item; } let &ref direct = pair; *direct; }";
    let sites = sites(source);
    assert_eq!(sites.len(), 2);
    for site in &sites {
        assert!(site.edits.len() > 1);
        assert!(site.spans.len() > 1);
        let Some(pattern_edit) = site.edits.first() else {
            return;
        };
        let original = source
            .get(usize::from(pattern_edit.range.start())..usize::from(pattern_edit.range.end()));
        assert!(original.is_some_and(|text| text.starts_with("ref ")));
    }
}

#[test]
fn asks_for_worker_evidence_before_reporting() {
    let source = "fn inspect(value: Option<&i32>) { if let Some(ref item) = value { let _ = item; } }";
    let sites = sites(source);
    let Some(site) = sites.first() else {
        return;
    };
    let ask = site.ask();
    assert_eq!(ask.want, Want::ReferenceBinding);
    assert!(site.check(&Facts::default()).is_none());
    let facts = [Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]
    .into_iter()
    .collect::<Facts>();
    let Some(candidate) = site.check(&facts) else {
        return;
    };
    assert_eq!(candidate.lint.name, LINT.name);
    assert_eq!(candidate.range, site.range);
}

#[test]
fn includes_a_written_macro_argument_use_in_the_suggestion() {
    let source = "macro_rules! send { ($value:expr) => { let _ = $value; }; } fn inspect(value: &&i32) { let &ref item: &&i32 = value; send!(item); }";
    let sites = sites(source);
    assert_eq!(sites.len(), 1);
    assert!(sites.first().is_some_and(|site| site.edits.len() >= 2));
}

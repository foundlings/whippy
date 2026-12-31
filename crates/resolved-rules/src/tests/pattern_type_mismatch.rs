use super::Site;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, PatternReference, Provenance};

fn sites(text: &str) -> Vec<Site> {
    let parsed = SourceFile::parse(text, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

fn findings(sites: &[Site], reference: PatternReference) -> usize {
    let facts = sites
        .iter()
        .flat_map(Site::asks)
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Holds(ask.want == whippy_evidence::Want::PatternAdjustment(reference)),
        })
        .collect::<Facts>();
    sites
        .iter()
        .filter(|site| site.check(&facts).is_some())
        .count()
}

#[test]
fn recovers_written_match_let_and_parameter_controls() {
    let source = "\
        fn parameter((_left, _right): &(i32, i32)) {}\
        fn body(value: &Option<i32>, pair: &(i32, i32)) {\
            match value { Some(_) => (), None => () }\
            if let Some(_) = value {}\
            while let Some(_) = value { break; }\
            let (_left, _right) = pair;\
        }\
    ";
    let sites = sites(source);
    assert_eq!(findings(&sites, PatternReference::Shared), 5);
}

#[test]
fn emits_once_for_a_match_and_accepts_mutable_adjustments() {
    let source = "fn f(value: &mut Option<i32>) { match value { Some(_) => (), None => () } }";
    let sites = sites(source);
    assert_eq!(findings(&sites, PatternReference::Mutable), 1);
}

#[test]
fn includes_nested_patterns_and_or_alternatives() {
    let source = "\
        enum Value<'a> { A(&'a Option<i32>), B }\
        fn f(value: &Value<'_>) {\
            if let Value::A(Some(_)) | Value::B = value {}\
        }\
    ";
    let sites = sites(source);
    assert_eq!(findings(&sites, PatternReference::Shared), 1);
}

#[test]
fn does_not_create_sites_for_for_patterns_or_macros() {
    let source = "\
        macro_rules! check { ($value:expr) => { match $value { Some(_) => (), _ => () } } }\
        fn f(values: &[Option<i32>], value: &Option<i32>) {\
            for Some(_) in values {}\
            check!(value);\
        }\
    ";
    assert!(sites(source).is_empty());
}

#[test]
fn only_written_pattern_adjustment_evidence_can_report() {
    let parsed = SourceFile::parse(
        "fn f(value: &Option<i32>) { match *value { Some(_) => (), _ => () } }",
        Edition::Edition2024,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    let facts = Facts::default();
    assert_eq!(sites.len(), 1);
    assert!(sites.iter().all(|site| site.check(&facts).is_none()));
}

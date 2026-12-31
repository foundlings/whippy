use super::*;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Provenance};

fn reports(expression: &str, method_is_standard: bool) -> Option<&'static str> {
    let source = format!("fn f() {{ let _ = {expression}; }}");
    let parsed = SourceFile::parse(&source, Edition::Edition2024);
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))?;
    let ask = site.question();
    let facts = [Fact {
        ask,
        answer: Answer::Holds(method_is_standard),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect::<whippy_evidence::Facts>();
    site.check(&facts).map(|candidate| candidate.message)
}

#[test]
fn literal_values_need_standard_str_method_evidence() {
    assert_eq!(
        reports("\"\".is_empty()", true),
        Some("this expression always evaluates to true")
    );
    assert_eq!(
        reports("\"text\".is_empty()", true),
        Some("this expression always evaluates to false")
    );
    assert_eq!(
        reports("b\"\".is_empty()", true),
        Some("this expression always evaluates to true")
    );
    assert_eq!(
        reports("b\"bytes\".is_empty()", true),
        Some("this expression always evaluates to false")
    );
    assert_eq!(reports("\"\".is_empty()", false), None);
    assert_eq!(reports("value.is_empty()", true), None);
}

#[test]
fn lowers_written_local_receivers_for_worker_evidence() {
    let parsed = SourceFile::parse(
        "fn f() { let empty = \"\"; let alias = empty; let _ = alias.is_empty(); let bytes = b\"x\"; let _ = bytes.is_empty(); }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(Site::lower)
        .collect();
    assert_eq!(sites.len(), 2);
}

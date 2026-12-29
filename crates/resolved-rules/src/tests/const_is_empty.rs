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

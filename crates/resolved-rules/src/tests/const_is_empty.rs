use super::*;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Provenance, Want};

fn reports(
    expression: &str,
    method_is_standard: bool,
    emptiness: Option<bool>,
) -> Option<&'static str> {
    let source = format!("fn f() {{ let _ = {expression}; }}");
    let parsed = SourceFile::parse(&source, Edition::Edition2024);
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))?;
    let facts = site
        .questions()
        .into_iter()
        .map(|ask| Fact {
            ask,
            answer: if ask.want == Want::StringEmptiness {
                emptiness.map_or(
                    Answer::Unavailable(whippy_evidence::Reason::UnknownConstValue),
                    Answer::Holds,
                )
            } else {
                Answer::Holds(method_is_standard)
            },
            provenance: Provenance::Source,
        })
        .collect::<whippy_evidence::Facts>();
    site.check(&facts).map(|candidate| candidate.message)
}

#[test]
fn literal_values_need_standard_str_method_evidence() {
    assert_eq!(
        reports("\"\".is_empty()", true, Some(true)),
        Some("this expression always evaluates to true")
    );
    assert_eq!(
        reports("\"text\".is_empty()", true, Some(false)),
        Some("this expression always evaluates to false")
    );
    assert_eq!(
        reports("b\"\".is_empty()", true, Some(true)),
        Some("this expression always evaluates to true")
    );
    assert_eq!(
        reports("b\"bytes\".is_empty()", true, Some(false)),
        Some("this expression always evaluates to false")
    );
    assert_eq!(reports("\"\".is_empty()", false, Some(true)), None);
    assert_eq!(reports("value.is_empty()", true, None), None);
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
        .filter_map(|node| Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 2);
    assert!(sites.iter().all(|site| {
        site.questions()
            .iter()
            .any(|ask| ask.want == Want::StringEmptiness)
    }));
}

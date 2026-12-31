use crate::extraction::control;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn lowers_the_written_shape_and_requires_proof() {
    control(
        super::lower,
        r#"fn f() { if x.is_none() { x.unwrap(); } }"#,
        Some((Want::PanickingExtraction, "x.unwrap")),
    );
    control(super::lower, r#"fn f() { x.unwrap(); }"#, None);
}

#[test]
fn lowers_a_written_formatted_unwrap_in_the_panicking_branch() {
    let source = SourceFile::parse(
        "fn f(value: Option<u8>) { if value.is_some() {} else { println!(\"{:?}\", value.unwrap()); } }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = source
        .syntax()
        .descendants()
        .flat_map(|node| super::lower_macro(&node))
        .collect();
    assert_eq!(sites.len(), 1);
    let Some(site) = sites.first() else {
        return;
    };
    assert!(matches!(
        site.question().want,
        Want::PanickingMacroUnwrap(_)
    ));
    let facts = Facts::from_iter([Fact {
        ask: site.question(),
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]);
    assert!(site.check(&facts).is_some());
}

use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn literal_guards_and_type_evidence_for_boolean_branching() -> Result<(), Box<dyn std::error::Error>>
{
    let source = "fn f() { match !false { true => (), false => () }; match x { true if ready => (), _ => () }; match x { true => (), n => () }; match x { true if ready => (), true => (), _ => () }; }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let sites = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::BooleanMatch::lower(&node))
        .collect::<Vec<_>>();
    let [literal, typed] = sites.as_slice() else {
        return Err("expected direct and typed matches".into());
    };
    assert!(literal.check(&Facts::default()).is_some());
    let ask = typed.question().ok_or("missing bool type query")?;
    assert_eq!(ask.want, Want::Boolean);
    assert!(typed.check(&Facts::default()).is_none());
    let facts = [Fact {
        ask,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(typed.check(&facts).is_some());
    Ok(())
}

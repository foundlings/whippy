use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type};

#[test]
fn empty_fallbacks_and_standard_constructor_evidence() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn f() {
        match x { Some(n) => use_value(n), _ => () }
        match x { Some(n) => use_value(n), None => {} }
        match x { Some(n) if ok => use_value(n), _ => () }
        match x { Some(n) => use_value(n), _ => { /* retained */ } }
    }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::TwoArms::lower(&node))
        .collect();
    let [direct, typed, comment] = sites.as_slice() else {
        return Err("expected three match sites");
    };
    assert!(super::check(direct, &Facts::default()).is_some());
    assert!(super::check(typed, &Facts::default()).is_none());
    assert!(super::check(comment, &Facts::default()).is_none());
    let facts = [Fact {
        ask: typed.question().ok_or("no type question")?,
        answer: Answer::Type(Type::Adt {
            origin: Origin::Builtin,
            path: "option::Option".into(),
            arguments: Vec::new(),
        }),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(super::check(typed, &facts).is_some());
    Ok(())
}

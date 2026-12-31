use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type};

use crate::return_and_then::Site;

fn sites(source: &str) -> Vec<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| Site::lower(&call))
        .collect()
}

#[test]
fn finds_only_returned_option_and_result_and_then_calls() {
    let found = sites(
        "fn tail(x: Option<u8>) -> Option<u8> { x.and_then(|n| Some(n)) }\
         fn early(x: Result<u8, ()>) -> Result<u8, ()> { return x.and_then(|n| Ok(n)); }\
         fn arm(x: Option<u8>, b: bool) -> Option<u8> { match b { true => x.and_then(|n| Some(n)), false => None } }\
         fn local(x: Option<u8>) -> Option<u8> { let y = x.and_then(|n| Some(n)); y }\
         struct Custom; impl Custom { fn and_then(&self, f: impl FnOnce(u8) -> Option<u8>) -> Option<u8> { f(1) } }\
         fn custom(x: Custom) -> Option<u8> { x.and_then(|n| Some(n)) }",
    );
    assert_eq!(found.len(), 3);
}

#[test]
fn reports_only_builtin_option_or_result_receiver_types() -> Result<(), &'static str> {
    let site = sites("fn tail(x: Option<u8>) -> Option<u8> { x.and_then(|n| Some(n)) }")
        .into_iter()
        .next()
        .ok_or("missing site")?;
    assert!(site.check(&Facts::default()).is_none());
    let ask = site.ask();
    let facts = [Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Type(Type::Adt {
            origin: Origin::Builtin,
            path: "option::Option".into(),
            arguments: vec![Type::Integer("u8".into())],
        }),
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

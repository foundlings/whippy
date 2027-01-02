use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Definition, Fact, Facts, Origin, Owner, Provenance, Type};

use crate::return_and_then::Site;

fn sites(source: &str) -> Vec<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| Site::lower(call.syntax()))
        .collect()
}

#[test]
fn finds_returned_method_call_shapes_and_excludes_non_tail_calls() {
    let found = sites(
        "fn tail(x: Option<u8>) -> Option<u8> { x.and_then(|n| Some(n)) }\
         fn early(x: Result<u8, ()>) -> Result<u8, ()> { return x.and_then(|n| Ok(n)); }\
         fn arm(x: Option<u8>, b: bool) -> Option<u8> { match b { true => x.and_then(|n| Some(n)), false => None } }\
         fn condition(x: Option<bool>) -> Option<u8> { if x.and_then(|value| Some(value)).unwrap_or(false) { Some(1) } else { None } }\
         fn local(x: Option<u8>) -> Option<u8> { let y = x.and_then(|n| Some(n)); y }\
         macro_rules! generated { ($value:expr) => { $value.and_then(|n| Some(n)) }; }\
         fn expanded(x: Option<u8>) -> Option<u8> { generated!(x) }\
         struct Custom; impl Custom { fn and_then(&self, f: impl FnOnce(u8) -> Option<u8>) -> Option<u8> { f(1) } }\
         fn custom(x: Custom) -> Option<u8> { x.and_then(|n| Some(n)) }",
    );
    assert_eq!(found.len(), 4);
}

#[test]
fn follows_break_values_only_when_their_target_is_returned() {
    let found = sites(
        "fn nearest(x: Option<u8>) -> Option<u8> { loop { break x.and_then(|n| if n > 0 { Some(n + 1) } else { None }); } }\
         fn outer(x: Option<u8>) -> Option<u8> { 'outer: loop { loop { break 'outer x.and_then(|n| if n > 0 { Some(n + 1) } else { None }); } } }\
         fn block(x: Option<u8>) -> Option<u8> { 'value: { break 'value x.and_then(|n| if n > 0 { Some(n + 1) } else { None }); } }\
         fn match_arm(x: Option<u8>, b: bool) -> Option<u8> { match b { true => 'value: { break 'value x.and_then(|n| if n > 0 { Some(n + 1) } else { None }); }, false => None } }\
         fn discarded(x: Option<u8>) -> Option<u8> { loop { let _ = loop { break x.and_then(|n| if n > 0 { Some(n + 1) } else { None }); }; break None; } }\
         fn assigned(x: Option<u8>) -> Option<u8> { let y = 'value: { break 'value x.and_then(|n| if n > 0 { Some(n + 1) } else { None }); }; y }",
    );
    assert_eq!(found.len(), 4);
}

#[test]
fn break_replacement_uses_clippy_blockification_and_indentation() -> Result<(), &'static str> {
    let mut site = sites(
        "fn f(x: Option<u8>) -> Option<u8> {\n    loop {\n        break x.and_then(|n| if n > 0 { Some(n + 1) } else { None });\n    }\n}",
    )
    .into_iter()
    .next()
    .ok_or("missing break site")?;
    assert_eq!(
        site.take_break_replacement().as_deref(),
        Some(
            "({\n            let n = x?;\n            if n > 0 { Some(n + 1) } else { None }\n        })"
        )
    );
    Ok(())
}

#[test]
fn reports_only_builtin_option_or_result_receiver_types() -> Result<(), &'static str> {
    let site = sites("fn tail(x: Option<u8>) -> Option<u8> { x.and_then(|n| Some(n)) }")
        .into_iter()
        .next()
        .ok_or("missing site")?;
    assert!(site.check(&Facts::default()).is_none());
    let ask = site.ask();
    let facts = [
        standard_method(&site),
        Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Type(Type::Adt {
                origin: Origin::Builtin,
                path: "option::Option".into(),
                arguments: vec![Type::Integer("u8".into())],
            }),
        },
    ]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());

    let custom = sites(
        "struct Custom; impl Custom { fn and_then(&self, f: impl FnOnce(u8) -> Option<u8>) -> Option<u8> { f(1) } } fn custom(x: Custom) -> Option<u8> { x.and_then(|n| Some(n)) }",
    )
    .into_iter()
    .next()
    .ok_or("missing custom call")?;
    let ask = custom.ask();
    let facts = [Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Type(Type::Adt {
            origin: Origin::Local,
            path: "Custom".into(),
            arguments: Vec::new(),
        }),
    }]
    .into_iter()
    .collect();
    assert!(custom.check(&facts).is_none());
    Ok(())
}

#[test]
fn suppresses_reference_payloads_borrowing_from_temporary_receivers() -> Result<(), &'static str> {
    let site = sites(
        "fn temporary() -> Option<usize> { String::from(\"prefix\").strip_prefix('p').and_then(|tail| Some(tail.len())) }",
    )
    .into_iter()
    .next()
    .ok_or("missing site")?;
    let receiver = site.ask();
    let owner = site
        .temporary_asks()
        .next()
        .ok_or("missing temporary owner")?;
    let facts = [
        standard_method(&site),
        Fact {
            ask: receiver,
            provenance: Provenance::Source,
            answer: Answer::Type(Type::Adt {
                origin: Origin::Builtin,
                path: "option::Option".into(),
                arguments: vec![Type::Reference(Box::new(Type::Other))],
            }),
        },
        Fact {
            ask: owner,
            provenance: Provenance::Source,
            answer: Answer::Type(Type::Adt {
                origin: Origin::Builtin,
                path: "string::String".into(),
                arguments: Vec::new(),
            }),
        },
    ]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_none());
    Ok(())
}

fn standard_method(site: &Site) -> Fact {
    Fact {
        ask: site.method_ask(),
        provenance: Provenance::Source,
        answer: Answer::Definition(Definition::Method {
            owner: Owner::Inherent {
                origin: Origin::Builtin,
                path: "option::Option".into(),
            },
            name: "and_then".into(),
        }),
    }
}

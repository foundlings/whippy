use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Ask, Fact, Facts, Provenance, Span, Type, Want};

fn span_for(source: &str, fragment: &str) -> Option<Span> {
    let start = source.rfind(fragment)?;
    Some(Span {
        start: u32::try_from(start).ok()?,
        end: u32::try_from(start.checked_add(fragment.len())?).ok()?,
    })
}

fn fact(ask: Ask, answer: Answer) -> Fact {
    Fact {
        ask,
        provenance: Provenance::Source,
        answer,
    }
}

fn reports(source: &str, adjusted: Option<Span>) -> Option<bool> {
    let file = SourceFile::parse(source, Edition::Edition2024);
    let site = file
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))?;
    if let Some(span) = adjusted {
        assert_eq!(
            site.unadjusted_value,
            Ask {
                span,
                want: Want::UnadjustedExpression
            }
        );
    }
    let facts = site.questions(super::UnitPolicy::SuppressMap).map(|ask| {
        let answer = if ask.want == Want::Unit {
            Answer::Holds(false)
        } else if matches!(ask.want, Want::Type | Want::Receiver) {
            Answer::Type(Type::Integer("i32".to_owned()))
        } else {
            Answer::Holds(ask.want != Want::UnadjustedExpression || adjusted != Some(ask.span))
        };
        fact(ask, answer)
    });
    Some(
        site.check(&Facts::from_iter(facts), super::UnitPolicy::SuppressMap)
            .is_some(),
    )
}

fn lowered(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| Site::lower(&node).is_some())
}

#[test]
fn accepts_direct_option_branch_and_rejects_other_shapes() {
    assert!(lowered(
        "fn f(x: Option<i32>) { match x { Some(_) => Some(1), None => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) { match x { Some(v) => Some(v), None => None, _ => None } }"
    ));
    assert!(!lowered(
        "enum Maybe<T> { Some(T), None } fn f(x: Maybe<i32>) { match x { Maybe::Some(v) => Some(v), Maybe::None => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<Option<i32>>) -> Option<i32> { match x { Some(v) => Some(v?), None => None } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>, y: i32) { match x { Some(v) => Some((v, y)), None => None } }"
    ));
}

#[test]
fn requires_unadjusted_values_in_the_some_arm() {
    let simple = "fn f(value: Option<i32>) -> Option<i32> { match value { Some(item) => Some(item + 1), None => None } }";
    assert_eq!(reports(simple, None), Some(true));

    let coercing = "fn f(value: &String) { let _: Option<&str> = match Some(value) { Some(item) => Some(item), None => None }; }";
    let result = span_for(coercing, "item").and_then(|span| reports(coercing, Some(span)));
    assert_eq!(result, Some(false));
}

#[test]
fn unit_methods_require_policy_and_complete_evidence() -> Result<(), &'static str> {
    use super::UnitPolicy::{AllowMap, SuppressMap};
    let source = "fn f(mut v: Option<String>) { match &mut v { Some(x) => Some(x.clear()), None => None }; }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    let site = file
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing method mapping")?;
    let enabled = site.questions(AllowMap).collect::<Vec<_>>();
    assert!(enabled.len() > site.questions(SuppressMap).count());
    let facts = |skip: Option<Ask>| {
        Facts::from_iter(
            enabled
                .iter()
                .copied()
                .filter(|ask| Some(*ask) != skip)
                .map(|ask| {
                    let answer = if matches!(ask.want, Want::Type | Want::Receiver) {
                        Answer::Type(Type::Adt {
                            origin: whippy_evidence::Origin::Builtin,
                            path: "option::Option".to_owned(),
                            arguments: Vec::new(),
                        })
                    } else {
                        Answer::Holds(true)
                    };
                    fact(ask, answer)
                }),
        )
    };
    assert!(site.check(&facts(None), SuppressMap).is_none());
    assert_eq!(
        site.check(&facts(None), AllowMap)
            .and_then(|(_, edit)| edit),
        Some("v.as_mut().map(|x| x.clear())")
    );
    for ask in &enabled {
        assert!(
            site.check(&facts(Some(*ask)), AllowMap).is_none(),
            "{ask:?}"
        );
    }
    Ok(())
}

#[test]
fn only_resolved_safe_functions_replace_forwarding_closures() -> Result<(), &'static str> {
    use super::UnitPolicy::SuppressMap;
    let source = "fn example(input: Option<i32>) { unsafe { match input { Some(x) => Some(f(x)), None => None }; } }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    let site = file
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing unsafe context")?;
    for (forward, expected) in [
        (None, None),
        (Some(false), Some("input.map(|x| f(x))")),
        (Some(true), Some("input.map(f)")),
    ] {
        let facts = Facts::from_iter(site.questions(SuppressMap).filter_map(|ask| {
            let answer = if ask.want == Want::MapFunctionItem {
                Answer::Holds(forward?)
            } else if matches!(ask.want, Want::Type | Want::Receiver) {
                Answer::Type(Type::Adt {
                    origin: whippy_evidence::Origin::Builtin,
                    path: "option::Option".to_owned(),
                    arguments: Vec::new(),
                })
            } else {
                Answer::Holds(ask.want != Want::Unit)
            };
            Some(fact(ask, answer))
        }));
        let (_, edit) = site.check(&facts, SuppressMap).ok_or("missing mapping")?;
        assert_eq!(edit, expected);
    }
    Ok(())
}

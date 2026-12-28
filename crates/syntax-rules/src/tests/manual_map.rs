use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Ask, Fact, Facts, Provenance, Span, Type, Want};

fn span_for(source: &str, fragment: &str, offset: usize) -> Option<Span> {
    let start = source.rfind(fragment)?.checked_add(offset)?;
    Some(Span {
        start: u32::try_from(start).ok()?,
        end: u32::try_from(start.checked_add(1)?).ok()?,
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
    let mut facts = site
        .questions()
        .map(|ask| {
            let answer = match ask.want {
                Want::Unit => Answer::Holds(false),
                Want::Type | Want::Receiver => Answer::Type(Type::Integer("i32".to_owned())),
                _ => Answer::Holds(true),
            };
            fact(ask, answer)
        })
        .collect::<Vec<_>>();
    if let Some(span) = adjusted {
        facts.push(fact(
            Ask {
                span,
                want: Want::UnadjustedExpression,
            },
            Answer::Holds(false),
        ));
    }
    Some(site.check(&Facts::from_iter(facts)).is_some())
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
    let result = span_for(coercing, "Some(item)", "Some(".len())
        .and_then(|span| reports(coercing, Some(span)));
    assert_eq!(result, Some(false));
}

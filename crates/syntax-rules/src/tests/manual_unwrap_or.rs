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

fn reports(source: &str, mismatch: Option<(Span, Span)>) -> Option<bool> {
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
                Want::Type | Want::Receiver => Answer::Type(Type::Integer("i32".to_owned())),
                _ => Answer::Holds(true),
            };
            fact(ask, answer)
        })
        .collect::<Vec<_>>();
    if let Some((some_span, fallback_span)) = mismatch {
        facts.push(fact(
            Ask {
                span: some_span,
                want: Want::Type,
            },
            Answer::Type(Type::Integer("i32".to_owned())),
        ));
        facts.push(fact(
            Ask {
                span: fallback_span,
                want: Want::Type,
            },
            Answer::Type(Type::Integer("u32".to_owned())),
        ));
    }
    Some(site.check(&Facts::from_iter(facts), false).is_some())
}

fn lowered(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| Site::lower(&node).is_some())
}

#[test]
fn only_literal_fallbacks_can_move_into_unwrap_or() {
    assert!(lowered(
        "fn f(x: Option<i32>) -> i32 { match x { Some(v) => v, None => 7 } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) -> i32 { match x { Some(v) => v, None => make_value() } }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) -> i32 { match x { Some(v) => v + 1, None => 7 } }"
    ));
}

#[test]
fn requires_equal_types_for_both_unwrap_or_branches() {
    let simple = "fn f(value: Option<i32>) -> i32 { match value { Some(item) => item, None => 7 } }";
    assert_eq!(reports(simple, None), Some(true));

    let coercing = "fn f(value: Option<&std::rc::Rc<str>>) -> &str { match value { Some(item) => item, None => \"anonymous\" } }";
    let result = match (
        span_for(coercing, "=> item", "=> ".len()),
        span_for(coercing, "\"anonymous\"", 0),
    ) {
        (Some(some_span), Some(fallback_span)) => {
            reports(coercing, Some((some_span, fallback_span)))
        }
        _ => None,
    };
    assert_eq!(result, Some(false));
}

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

fn reports(source: &str, mismatch: Option<(Span, Span)>) -> Option<bool> {
    let file = SourceFile::parse(source, Edition::Edition2024);
    let site = file
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))?;
    if let Some((some_span, fallback_span)) = mismatch {
        assert_eq!(
            site.some_type,
            Ask {
                span: some_span,
                want: Want::Type
            }
        );
        assert_eq!(
            site.none_type,
            Ask {
                span: fallback_span,
                want: Want::Type
            }
        );
    }
    let facts = site.questions().map(|ask| {
        let answer = if matches!(ask.want, Want::Type | Want::Receiver) {
            let name = if mismatch.is_some() && ask == site.none_type {
                "u32"
            } else {
                "i32"
            };
            Answer::Type(Type::Integer(name.to_owned()))
        } else {
            Answer::Holds(true)
        };
        fact(ask, answer)
    });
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
fn accepts_constant_arithmetic_but_rejects_calls_and_changed_payloads() {
    assert!(lowered(
        "fn f(x: Option<i32>) -> i32 { match x { Some(v) => v, None => 7 } }"
    ));
    assert!(lowered(
        "fn f(x: Option<i32>) -> i32 { match x { Some(v) => v, None => 2 + 3 } }"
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
    let simple =
        "fn f(value: Option<i32>) -> i32 { match value { Some(item) => item, None => 7 } }";
    assert_eq!(reports(simple, None), Some(true));

    let coercing = "fn f(value: Option<&std::rc::Rc<str>>) -> &str { match value { Some(item) => item, None => \"anonymous\" } }";
    // Expected &str return types now reject the rewrite before asking for facts.
    assert!(!lowered(coercing));
    let coercing = "fn f(value: Option<&std::rc::Rc<str>>) { let _ = match value { Some(item) => item, None => \"anonymous\" }; }";
    let result = match (
        span_for(coercing, "item"),
        span_for(coercing, "\"anonymous\""),
    ) {
        (Some(some_span), Some(fallback_span)) => {
            reports(coercing, Some((some_span, fallback_span)))
        },
        _ => None,
    };
    assert_eq!(result, Some(false));
}

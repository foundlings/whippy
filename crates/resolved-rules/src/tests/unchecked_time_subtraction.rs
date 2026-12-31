#![allow(
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used
)]

use super::{LINT, Site};
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Constant, Fact, Facts, Origin, Span, Type, Want};
use whippy_levels::Level;

fn lowered(source: &str) -> Option<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
}

fn duration() -> Type {
    Type::Adt {
        origin: Origin::Builtin,
        path: "time::Duration".to_owned(),
        arguments: Vec::new(),
    }
}

fn instant() -> Type {
    Type::Adt {
        origin: Origin::Builtin,
        path: "time::Instant".to_owned(),
        arguments: Vec::new(),
    }
}

fn fact(span: Span, want: Want, answer: Answer) -> Fact {
    Fact {
        ask: whippy_evidence::Ask { span, want },
        provenance: whippy_evidence::Provenance::Source,
        answer,
    }
}

fn known_duration_facts(site: &Site, left: i128, right: i128) -> Facts {
    let asks = site.asks();
    Facts::from_iter([
        fact(asks[0].span, asks[0].want, Answer::Type(duration())),
        fact(asks[1].span, asks[1].want, Answer::Type(duration())),
        fact(
            asks[2].span,
            asks[2].want,
            Answer::Constant(Constant::Integer(left)),
        ),
        fact(
            asks[3].span,
            asks[3].want,
            Answer::Constant(Constant::Integer(right)),
        ),
    ])
}

#[test]
fn reports_unknown_and_underflowing_duration_subtraction() {
    let Some(site) = lowered("fn f(left: Duration, right: Duration) { let _ = left - right; }")
    else {
        panic!("duration subtraction should lower");
    };
    let facts = Facts::from_iter([
        fact(
            site.asks()[0].span,
            site.asks()[0].want,
            Answer::Type(duration()),
        ),
        fact(
            site.asks()[1].span,
            site.asks()[1].want,
            Answer::Type(duration()),
        ),
        fact(
            site.asks()[2].span,
            site.asks()[2].want,
            Answer::Constant(Constant::Runtime),
        ),
        fact(
            site.asks()[3].span,
            site.asks()[3].want,
            Answer::Constant(Constant::Runtime),
        ),
    ]);
    assert_eq!(
        site.check(&facts, None, None)
            .map(|candidate| candidate.lint.name),
        Some(LINT.name)
    );

    let underflow = known_duration_facts(&site, 1_000_000, 2_000_000);
    assert_eq!(
        site.check(&underflow, None, None)
            .map(|candidate| candidate.message),
        Some("unchecked subtraction of two `Duration` that will underflow")
    );
}

#[test]
fn keeps_proven_safe_duration_subtraction_quiet() {
    let Some(site) =
        lowered("fn f() { let _ = Duration::from_millis(2) - Duration::from_millis(1); }")
    else {
        panic!("duration subtraction should lower");
    };
    let safe = known_duration_facts(&site, 2_000_000, 1_000_000);
    assert!(site.check(&safe, None, None).is_none());
}

#[test]
fn unresolved_operand_types_stay_quiet() {
    let Some(site) = lowered("fn f(left: Duration, right: Duration) { let _ = left - right; }")
    else {
        panic!("duration subtraction should lower");
    };
    assert!(site.check(&Facts::default(), None, None).is_none());
}

#[test]
fn accepts_only_instant_minus_duration() {
    let Some(site) =
        lowered("fn f(instant: Instant, duration: Duration) { let _ = instant - duration; }")
    else {
        panic!("time subtraction should lower");
    };
    let facts = Facts::from_iter([
        fact(
            site.asks()[0].span,
            site.asks()[0].want,
            Answer::Type(instant()),
        ),
        fact(
            site.asks()[1].span,
            site.asks()[1].want,
            Answer::Type(duration()),
        ),
        fact(
            site.asks()[2].span,
            site.asks()[2].want,
            Answer::Constant(Constant::Runtime),
        ),
        fact(
            site.asks()[3].span,
            site.asks()[3].want,
            Answer::Constant(Constant::Runtime),
        ),
    ]);
    assert!(matches!(
        site.check(&facts, None, None),
        Some(Candidate { lint, .. }) if lint.name == LINT.name
    ));
}

#[test]
fn requires_standard_sub_method_evidence() {
    let Some(site) = lowered("fn f(left: Duration, right: Duration) { let _ = left.sub(right); }")
    else {
        panic!("method subtraction should lower");
    };
    assert_eq!(
        site.asks().last().map(|ask| ask.want),
        Some(Want::StandardSubMethod)
    );
    assert_eq!(LINT.default, Level::Allow);
}

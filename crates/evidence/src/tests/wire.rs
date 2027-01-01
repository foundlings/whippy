use super::*;

#[test]
fn a_reply_with_a_wide_integer_survives_the_wire() -> Result<(), serde_json::Error> {
    let reply = Response::Facts {
        facts: vec![Fact {
            ask: Ask {
                span: Span { start: 1, end: 2 },
                want: Want::Constant,
            },
            provenance: Provenance::Source,
            answer: Answer::Constant(Constant::Integer(i128::MIN)),
        }],
    };
    let text = serde_json::to_string(&reply)?;
    assert_eq!(serde_json::from_str::<Response>(&text)?, reply);
    Ok(())
}

#[test]
fn receiver_adjustment_evidence_survives_the_wire() -> Result<(), serde_json::Error> {
    let reply = Response::Facts {
        facts: vec![Fact {
            ask: Ask {
                span: Span { start: 3, end: 22 },
                want: Want::IteratorCheck(IteratorCheck::ExplicitIntoIterLoop),
            },
            provenance: Provenance::Source,
            answer: Answer::ReceiverAdjustment(Some(ReceiverAdjustment::ReborrowMut)),
        }],
    };
    let text = serde_json::to_string(&reply)?;
    assert_eq!(serde_json::from_str::<Response>(&text)?, reply);
    Ok(())
}

#[test]
fn tuple_array_conversion_questions_survive_the_wire() -> Result<(), serde_json::Error> {
    let want = Want::TupleArrayConversion;
    let text = serde_json::to_string(&want)?;
    assert_eq!(serde_json::from_str::<Want>(&text)?, want);
    Ok(())
}

#[test]
fn string_like_indexing_survives_the_wire() -> Result<(), serde_json::Error> {
    let reply = Response::Facts {
        facts: vec![Fact {
            ask: Ask {
                span: Span { start: 1, end: 4 },
                want: Want::Indexing,
            },
            provenance: Provenance::Source,
            answer: Answer::Indexing(Some(Indexing {
                collection: IndexedCollection::StringLike,
                argument: IndexArgument::Range {
                    start: None,
                    end: RangeEnd::Unbounded,
                },
            })),
        }],
    };
    let text = serde_json::to_string(&reply)?;
    assert_eq!(serde_json::from_str::<Response>(&text)?, reply);
    Ok(())
}

#[test]
fn formatting_trait_questions_and_impl_checks_keep_their_wire_names()
-> Result<(), serde_json::Error> {
    assert_eq!(
        serde_json::to_string(&FormattingTrait::Display)?,
        "\"display\""
    );
    assert_eq!(serde_json::to_string(&FormattingTrait::Debug)?, "\"debug\"");
    assert_eq!(
        serde_json::to_string(&StringFact::DisplayToString)?,
        "\"display_to_string\""
    );
    assert_eq!(
        serde_json::to_string(&ImplementationCheck::InherentToString)?,
        "\"inherent_to_string\""
    );
    assert_eq!(
        serde_json::to_string(&ImplementationCheck::InherentToStringShadowDisplay)?,
        "\"inherent_to_string_shadow_display\""
    );
    let want = Want::FormattingBorrow(FormattingTrait::Display);
    let text = serde_json::to_string(&want)?;
    assert_eq!(serde_json::from_str::<Want>(&text)?, want);
    let assertion = MacroOperand::AssertionComparison;
    assert_eq!(
        serde_json::to_string(&assertion)?,
        "\"assertion_comparison\""
    );
    let want = Want::MacroOperand(assertion);
    let text = serde_json::to_string(&want)?;
    assert_eq!(serde_json::from_str::<Want>(&text)?, want);
    Ok(())
}

#[test]
fn future_checks_keep_their_wire_names() -> Result<(), serde_json::Error> {
    for check in [
        FutureCheck::Expression,
        FutureCheck::FunctionReturn,
        FutureCheck::WakeImplementation,
        FutureCheck::WakerClone,
    ] {
        let want = Want::FutureCheck(check);
        let text = serde_json::to_string(&want)?;
        assert_eq!(serde_json::from_str::<Want>(&text)?, want);
    }
    Ok(())
}

#[test]
fn receiver_adjustments_are_distinct_on_the_wire() -> Result<(), serde_json::Error> {
    for value in [
        DisplayReceiver::Direct,
        DisplayReceiver::Adjusted,
        DisplayReceiver::Unsupported,
    ] {
        let fact = Answer::DisplayReceiver(value);
        let json = serde_json::to_string(&fact)?;
        assert_eq!(serde_json::from_str::<Answer>(&json)?, fact);
    }
    Ok(())
}

#[test]
fn debug_assertion_mutations_keep_definite_and_unknown_calls_on_the_wire()
-> Result<(), serde_json::Error> {
    let want = Want::DebugAssertionMutation;
    let text = serde_json::to_string(&want)?;
    assert_eq!(serde_json::from_str::<Want>(&text)?, want);
    let answer = Answer::DebugAssertionMutations(DebugAssertionMutations {
        calls: vec![Span { start: 3, end: 12 }],
        unresolved: vec![Span { start: 15, end: 22 }],
    });
    let text = serde_json::to_string(&answer)?;
    assert_eq!(serde_json::from_str::<Answer>(&text)?, answer);
    Ok(())
}

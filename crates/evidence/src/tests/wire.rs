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

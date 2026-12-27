use super::check;
use crate::indexing_slicing::Access;
use ra_ap_syntax::{AstNode, Edition, SourceFile, TextSize};
use whippy_evidence::{Answer, Fact, Facts, IndexArgument, IndexedCollection, Indexing, Provenance};

fn candidate(
    collection: IndexedCollection,
    argument: IndexArgument,
) -> Result<Option<whippy_candidate::Candidate>, String> {
    let tree = SourceFile::parse("fn f() { let _ = &value[0..1]; }", Edition::Edition2024).tree();
    let access = tree
        .syntax()
        .descendants()
        .find_map(|node| Access::lower(&node))
        .ok_or_else(|| "no index site".to_owned())?;
    let facts = [Fact {
        ask: access.ask(),
        provenance: Provenance::Source,
        answer: Answer::Indexing(Some(Indexing {
            collection,
            argument,
        })),
    }]
    .into_iter()
    .collect::<Facts>();
    Ok(check(&access, &facts))
}

#[test]
fn reports_only_string_ranges_with_the_clippy_primary_span() -> Result<(), String> {
    let finding = candidate(
        IndexedCollection::StringLike,
        IndexArgument::Range {
            start: Some(whippy_evidence::Constant::Integer(0)),
            end: whippy_evidence::RangeEnd::Exclusive(whippy_evidence::Constant::Integer(1)),
        },
    )?
    .ok_or_else(|| "string range was missed".to_owned())?;
    assert_eq!(finding.range.len(), TextSize::from(11));
    assert!(
        !candidate(
            IndexedCollection::SliceOrVec,
            IndexArgument::Range {
                start: None,
                end: whippy_evidence::RangeEnd::Unbounded,
            },
        )?
        .is_some()
    );
    assert!(
        !candidate(
            IndexedCollection::StringLike,
            IndexArgument::Element(whippy_evidence::Constant::Integer(0)),
        )?
        .is_some()
    );
    assert!(
        !candidate(
            IndexedCollection::LocalWithGet,
            IndexArgument::Range {
                start: None,
                end: whippy_evidence::RangeEnd::Unbounded,
            },
        )?
        .is_some()
    );
    Ok(())
}

use super::{LINT, check};
use crate::indexing_slicing::Access;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{
    Answer, Constant, Fact, Facts, IndexArgument, IndexedCollection, Indexing, Provenance, RangeEnd,
};

fn candidate(
    source: &str,
    collection: IndexedCollection,
    argument: IndexArgument,
) -> Result<Option<(String, &'static str)>, String> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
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
    Ok(check(&access, &facts).map(|finding| {
        (
            tree.syntax().text().slice(finding.range).to_string(),
            finding.message,
        )
    }))
}

fn array(length: Option<usize>) -> IndexedCollection {
    IndexedCollection::Array { length }
}

#[test]
fn defaults_to_deny_as_a_separate_index_lint() {
    assert_eq!(LINT.name, "clippy::out_of_bounds_indexing");
    assert_eq!(LINT.default, whippy_levels::Level::Deny);
    assert_ne!(LINT.name, crate::indexing_slicing::LINT.name);
}

#[test]
fn reports_only_known_array_element_indices_outside_length() -> Result<(), String> {
    let found = candidate(
        "fn f() { let _ = array[4]; }",
        array(Some(4)),
        IndexArgument::Element(Constant::Integer(4)),
    )?
    .ok_or_else(|| "out-of-bounds element was missed".to_owned())?;
    assert_eq!(found, ("array[4]".to_owned(), "index is out of bounds"));
    for (collection, index) in [
        (array(Some(4)), Constant::Integer(3)),
        (array(None), Constant::Integer(8)),
        (array(Some(4)), Constant::Runtime),
        (array(Some(4)), Constant::Unknown),
        (IndexedCollection::SliceOrVec, Constant::Integer(8)),
        (IndexedCollection::LocalWithGet, Constant::Integer(8)),
        (IndexedCollection::StringLike, Constant::Integer(8)),
        (array(Some(4)), Constant::Integer(-1)),
    ] {
        assert!(
            candidate(
                "fn f() { let _ = array[4]; }",
                collection,
                IndexArgument::Element(index),
            )?
            .is_none()
        );
    }
    Ok(())
}

#[test]
fn reports_only_violated_range_endpoints() -> Result<(), String> {
    let cases = [
        (
            "array[5..]",
            Some(Constant::Integer(5)),
            RangeEnd::Unbounded,
            "5",
        ),
        (
            "array[0..5]",
            Some(Constant::Integer(0)),
            RangeEnd::Exclusive(Constant::Integer(5)),
            "5",
        ),
        (
            "array[..=4]",
            None,
            RangeEnd::Inclusive(Constant::Integer(4)),
            "4",
        ),
    ];
    for (expression, start, end, primary) in cases {
        let source = format!("fn f() {{ let _ = &{expression}; }}");
        let found = candidate(&source, array(Some(4)), IndexArgument::Range { start, end })?
            .ok_or_else(|| format!("out-of-bounds range was missed: {expression}"))?;
        assert_eq!(found.0, primary);
        assert_eq!(found.1, "range is out of bounds");
    }
    for (expression, start, end) in [
        (
            "array[4..]",
            Some(Constant::Integer(4)),
            RangeEnd::Unbounded,
        ),
        (
            "array[0..4]",
            Some(Constant::Integer(0)),
            RangeEnd::Exclusive(Constant::Integer(4)),
        ),
        (
            "array[..=3]",
            None,
            RangeEnd::Inclusive(Constant::Integer(3)),
        ),
    ] {
        let source = format!("fn f() {{ let _ = &{expression}; }}");
        assert!(
            candidate(&source, array(Some(4)), IndexArgument::Range { start, end },)?.is_none()
        );
    }
    Ok(())
}

#[test]
fn nested_range_reports_the_array_endpoint_not_the_outer_slice() -> Result<(), String> {
    let tree = SourceFile::parse(
        "fn f() { let _ = &array[5..][..10]; }",
        Edition::Edition2024,
    )
    .tree();
    let mut findings = Vec::new();
    for node in tree.syntax().descendants() {
        let Some(access) = Access::lower(&node) else {
            continue;
        };
        let argument = if access.range_end.is_some() {
            IndexArgument::Range {
                start: None,
                end: RangeEnd::Exclusive(Constant::Integer(10)),
            }
        } else {
            IndexArgument::Range {
                start: Some(Constant::Integer(5)),
                end: RangeEnd::Unbounded,
            }
        };
        let collection = if access.range_end.is_some() {
            IndexedCollection::SliceOrVec
        } else {
            array(Some(4))
        };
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
        if let Some(finding) = check(&access, &facts) {
            findings.push(tree.syntax().text().slice(finding.range).to_string());
        }
    }
    assert_eq!(findings, ["5"]);
    Ok(())
}

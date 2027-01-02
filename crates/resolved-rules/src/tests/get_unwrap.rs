use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type, Want};

fn site(source: &str) -> Option<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
}

#[test]
fn lowers_only_get_unwrap_forms_and_immediate_dereference() {
    assert!(site("fn f(items: &[u8], i: usize) { let _ = items.get(i).unwrap(); }").is_some());
    assert!(
        site("fn f(items: &mut [u8], i: usize) { let _ = items.get_mut(i).unwrap(); }").is_some()
    );
    assert!(site("fn f(items: &[u8], i: usize) { let _ = *items.get(i).unwrap(); }").is_some());
    assert!(
        site("fn f(items: &[u8], i: usize) { let _ = items.get(i).unwrap().count_ones(); }")
            .is_some()
    );
    assert!(site("fn f(items: &[u8], i: usize) { let _ = items.get(i).unwrap_or(&0); }").is_none());
    assert!(site("fn f(i: usize) { let _ = Custom.get(i).unwrap(); }").is_some());
}

#[test]
fn requires_collection_and_receiver_type_evidence() -> Result<(), &'static str> {
    let source = "fn f(items: &[u8], i: usize) { let _ = items.get(i).unwrap(); }";
    let Some(found) = site(source) else {
        return Err("missing lookup");
    };
    let [collection, receiver] = found.questions();
    assert_eq!(
        collection.want,
        Want::CollectionUse(whippy_evidence::collection_use::CollectionUse::SliceFirst)
    );
    assert_eq!(receiver.want, Want::Type);
    assert!(found.check(&Facts::default()).is_none());

    let facts = [
        Fact {
            ask: collection,
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        },
        Fact {
            ask: receiver,
            provenance: Provenance::Source,
            answer: Answer::Type(Type::Reference(Box::new(Type::Other))),
        },
    ]
    .into_iter()
    .collect();
    assert!(found.check(&facts).is_some());
    Ok(())
}

#[test]
fn rejects_false_or_incomplete_evidence() -> Result<(), &'static str> {
    let Some(found) = site("fn f(items: &[u8], i: usize) { let _ = items.get(i).unwrap(); }")
    else {
        return Err("missing lookup");
    };
    let [collection, receiver] = found.questions();
    let false_collection = [
        Fact {
            ask: collection,
            provenance: Provenance::Source,
            answer: Answer::Holds(false),
        },
        Fact {
            ask: receiver,
            provenance: Provenance::Source,
            answer: Answer::Type(Type::Reference(Box::new(Type::Other))),
        },
    ]
    .into_iter()
    .collect();
    assert!(found.check(&false_collection).is_none());

    let unknown_receiver = [
        Fact {
            ask: collection,
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        },
        Fact {
            ask: receiver,
            provenance: Provenance::Source,
            answer: Answer::Type(Type::Unknown),
        },
    ]
    .into_iter()
    .collect();
    assert!(found.check(&unknown_receiver).is_none());
    Ok(())
}

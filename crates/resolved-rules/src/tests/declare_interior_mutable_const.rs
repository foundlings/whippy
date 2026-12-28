use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_a_resolved_standard_interior_mutable_type() -> Result<(), &'static str> {
    let parsed = SourceFile::parse("const VALUE: Cell<u8> = Cell::new(0);", Edition::CURRENT);
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing const")?;
    assert!(site.check(&Facts::default()).is_none());
    let fact = site
        .questions()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Listed(Some("core::cell::Cell".into())),
        })
        .collect();
    assert!(site.check(&fact).is_some());
    Ok(())
}

#[test]
fn skips_known_empty_standard_wrappers_and_accepts_core_paths() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "const EMPTY: Option<Cell<u8>> = None; const ATOM: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);",
        Edition::CURRENT,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    let empty = sites.first().ok_or("missing empty option")?;
    let empty_facts = empty
        .questions()
        .enumerate()
        .map(|(index, ask)| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Listed(Some(
                if index == 0 {
                    "core::cell::Cell"
                } else {
                    "option::Option"
                }
                .into(),
            )),
        })
        .collect();
    assert!(empty.check(&empty_facts).is_none());
    let atom = sites.get(1).ok_or("missing atomic const")?;
    let atom_facts = atom
        .questions()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Listed(Some("core::sync::atomic::AtomicUsize".into())),
        })
        .collect();
    assert!(atom.check(&atom_facts).is_some());
    Ok(())
}

#[test]
fn finds_standard_mutability_in_a_written_aggregate_initializer() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "struct Wrapper(Cell<u8>); const VALUE: Wrapper = Wrapper(Cell::new(0));",
        Edition::CURRENT,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing aggregate const")?;
    let facts = site
        .questions()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Listed(Some("core::cell::Cell".into())),
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

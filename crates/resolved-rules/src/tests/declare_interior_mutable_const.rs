use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Reason, Want};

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
            answer: if ask.want == Want::ActiveCellInitializer {
                Answer::Holds(true)
            } else {
                Answer::Listed(Some("core::cell::Cell".into()))
            },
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
            answer: if ask.want == Want::ActiveCellInitializer {
                Answer::Holds(true)
            } else {
                Answer::Listed(Some("core::cell::Cell".into()))
            },
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

#[test]
fn asks_about_qualified_associated_constant_initializers() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "use core::cell::Cell; enum Value { Mutable(Cell<u8>), Plain(u8) } impl Value { const ACTIVE: Self = Self::Mutable(Cell::new(1)); const VIA_ALIAS: Self = Self::ACTIVE; } const VALUE: Value = Value::VIA_ALIAS;",
        Edition::CURRENT,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .find(|site| site.name == "VALUE")
        .ok_or("missing aliased const")?;
    assert!(site.active_initializer.is_some());
    let facts = site
        .questions()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: if ask.want == Want::ActiveCellInitializer {
                Answer::Holds(true)
            } else {
                Answer::Listed(Some("core::cell::Cell".into()))
            },
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

#[test]
fn requires_the_active_initializer_shape_for_self_and_projected_types() -> Result<(), &'static str>
{
    let parsed = SourceFile::parse(
        "trait HasCell { type Output; const VALUE: Self::Output; } struct Example; impl HasCell for Example { type Output = Cell<u8>; const VALUE: Self::Output = Cell::new(3); } impl Example { const EMPTY: Option<Cell<u8>> = None; const ACTIVE: Option<Cell<u8>> = Some(Cell::new(4)); const UNUSED: Option<Cell<u8>> = { let _unused = Cell::new(5); None }; }",
        Edition::CURRENT,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    let active = sites
        .iter()
        .find(|site| site.name == "VALUE" && site.active_initializer.is_some())
        .ok_or("missing projected value")?;
    let empty = sites
        .iter()
        .find(|site| site.name == "EMPTY")
        .ok_or("missing empty value")?;
    let populated = sites
        .iter()
        .find(|site| site.name == "ACTIVE")
        .ok_or("missing active value")?;
    let unused = sites
        .iter()
        .find(|site| site.name == "UNUSED")
        .ok_or("missing unused temporary")?;
    let facts = |site: &Site| {
        site.questions()
            .map(|ask| Fact {
                ask,
                provenance: Provenance::Source,
                answer: if ask.want == Want::ActiveCellInitializer {
                    Answer::Holds(site.name != "UNUSED")
                } else if site
                    .empty_container
                    .as_ref()
                    .is_some_and(|path| path.question() == ask)
                {
                    Answer::Listed(Some("option::Option".into()))
                } else {
                    Answer::Listed(Some("core::cell::Cell".into()))
                },
            })
            .collect()
    };
    assert!(active.check(&facts(active)).is_some());
    assert!(empty.check(&facts(empty)).is_none());
    assert!(populated.check(&facts(populated)).is_some());
    assert!(unused.check(&facts(unused)).is_none());
    let unresolved = active
        .questions()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: if ask.want == Want::ActiveCellInitializer {
                Answer::Unavailable(Reason::Unresolved)
            } else {
                Answer::Listed(Some("core::cell::Cell".into()))
            },
        })
        .collect();
    assert!(active.check(&unresolved).is_none());
    Ok(())
}

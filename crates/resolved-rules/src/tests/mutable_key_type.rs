use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn requires_resolved_collection_and_interior_mutable_key() -> Result<(), &'static str> {
    let parsed = SourceFile::parse("fn f(_: HashMap<Cell<u8>, u8>) {}", Edition::CURRENT);
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Type::cast)
        .find_map(|ty| Site::lower(&ty))
        .ok_or("missing key site")?;
    assert!(site.check(&Facts::default()).is_none());
    let facts = site.questions(&[]).enumerate().map(|(index, ask)| Fact {
        ask,
        answer: match ask.want {
            Want::Listed if index == 0 => Answer::Listed(Some(
                "std::collections::hash::map::HashMap".into(),
            )),
            Want::Listed => Answer::Listed(Some("core::cell::Cell".into())),
            Want::MutableKeyFields => Answer::Holds(false),
            _ => Answer::Listed(None),
        },
        provenance: Provenance::Source,
    }).collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

#[test]
fn ignores_mutability_nested_inside_a_key_collection() -> Result<(), &'static str> {
    let source = "fn f(_: HashMap<BTreeMap<Cell<u8>, u8>, u8>) {}";
    let parsed = SourceFile::parse(source, Edition::CURRENT);
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Type::cast)
        .filter_map(|ty| Site::lower(&ty))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    let outer = sites.first().ok_or("missing outer map")?;
    let facts = outer.questions(&[]).map(|ask| Fact {
        ask,
        answer: match ask.want {
            Want::Listed => Answer::Listed(Some(
                "std::collections::hash::map::HashMap".into(),
            )),
            Want::MutableKeyFields => Answer::Holds(false),
            _ => Answer::Listed(Some("core::cell::Cell".into())),
        },
        provenance: Provenance::Source,
    }).collect();
    assert!(outer.check(&facts).is_none());
    Ok(())
}

#[test]
fn lowers_an_inferred_map_key_in_a_constructor_call() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn f() { let map = HashMap::<Cell<u8>, u8>::new(); }",
        Edition::CURRENT,
    );
    let call = parsed
        .tree()
        .syntax()
        .descendants()
        .find(|node| ast::PathExpr::can_cast(node.kind()))
        .ok_or("missing collection path")?;
    let site = Site::lower_expression(&call).ok_or("missing inferred key site")?;
    let facts = site.questions(&[]).enumerate().map(|(index, ask)| Fact {
        ask,
        answer: match ask.want {
            Want::Listed if index == 0 => Answer::Listed(Some(
                "std::collections::hash::map::HashMap".into(),
            )),
            Want::Listed => Answer::Listed(Some("core::cell::Cell".into())),
            Want::MutableKeyFields => Answer::Holds(false),
            _ => Answer::Listed(None),
        },
        provenance: Provenance::Source,
    }).collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

#[test]
fn reports_local_structs_with_direct_atomic_fields_and_tuple_elements() -> Result<(), &'static str> {
    let source = "use std::collections::HashSet; struct AtomicField(std::sync::atomic::AtomicUsize); struct Plain(u8); fn f(_: HashSet<AtomicField>, _: HashSet<(Plain, AtomicField)>) {}";
    let parsed = SourceFile::parse(source, Edition::CURRENT);
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Type::cast)
        .filter_map(|ty| Site::lower(&ty))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    for (site_index, site) in sites.into_iter().enumerate() {
        let mut field_index = 0;
        let facts = site.questions(&[]).map(|ask| {
            let answer = match ask.want {
                Want::Listed => Answer::Listed(Some(
                    "std::collections::hash::set::HashSet".into(),
                )),
                Want::MutableKeyFields => {
                    let mutable = field_index == site_index;
                    field_index += 1;
                    Answer::Holds(mutable)
                },
                _ => Answer::Listed(None),
            };
            Fact {
                ask,
                answer,
                provenance: Provenance::Source,
            }
        }).collect();
        assert!(site.check(&facts).is_some());
    }
    Ok(())
}

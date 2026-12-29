use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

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
    let answers = ["std::collections::hash::map::HashMap", "core::cell::Cell"];
    let facts = site
        .questions(&[])
        .zip(answers)
        .map(|(ask, path)| Fact {
            ask,
            answer: Answer::Listed(Some(path.into())),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

#[test]
fn reports_outer_maps_once_when_a_key_contains_another_map() -> Result<(), &'static str> {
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
    let outer_facts = outer
        .questions(&[])
        .enumerate()
        .map(|(index, ask)| Fact {
            ask,
            answer: Answer::Listed(Some(
                if index == 0 {
                    "std::collections::hash::map::HashMap"
                } else {
                    "core::cell::Cell"
                }
                .into(),
            )),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(outer.check(&outer_facts).is_some());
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
    let answers = ["std::collections::hash::map::HashMap", "core::cell::Cell"];
    let facts = site
        .questions(&[])
        .zip(answers)
        .map(|(ask, path)| Fact {
            ask,
            answer: Answer::Listed(Some(path.into())),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type};

fn sites(source: &str) -> Vec<Site> {
    SourceFile::parse(source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::ForExpr::cast)
        .filter_map(|loop_| Site::lower(&loop_))
        .collect()
}

fn facts(site: &Site, path: &str, origin: Origin) -> Facts {
    [Fact {
        ask: site.ask(),
        answer: Answer::Type(Type::Adt {
            origin,
            path: path.into(),
            arguments: Vec::new(),
        }),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect()
}

#[test]
fn matches_standard_hash_types_and_direct_iterators_after_reference_peeling() -> Result<(), &'static str> {
    let source = "fn f(map: &HashMap<u8, u8>, set: HashSet<u8>, iter: HashIter) { for _ in map {} for _ in &set {} for _ in iter {} }";
    let sites = sites(source);
    assert_eq!(sites.len(), 3);
    let map = facts(
        sites.first().ok_or("missing map loop")?,
        "collections::hash::map::HashMap",
        Origin::Builtin,
    );
    assert!(sites.first().ok_or("missing map loop")?.check(&map).is_some());
    let set = facts(
        sites.get(1).ok_or("missing set loop")?,
        "collections::hash::set::HashSet",
        Origin::Builtin,
    );
    assert!(sites.get(1).ok_or("missing set loop")?.check(&set).is_some());
    let iter = facts(
        sites.get(2).ok_or("missing iterator loop")?,
        "collections::hash::map::Iter",
        Origin::Builtin,
    );
    assert!(sites.get(2).ok_or("missing iterator loop")?.check(&iter).is_some());
    Ok(())
}

#[test]
fn rejects_ordered_types_wrappers_and_unknown_evidence() -> Result<(), &'static str> {
    let sites = sites("fn f(map: Map, wrapped: Wrapped) { for _ in map {} for _ in wrapped {} }");
    assert_eq!(sites.len(), 2);
    for (site, path, origin) in [
        (sites.first().ok_or("missing map loop")?, "collections::btree::map::BTreeMap", Origin::Builtin),
        (sites.get(1).ok_or("missing wrapper loop")?, "collections::hash::map::HashMap", Origin::Local),
    ] {
        assert!(site.check(&facts(site, path, origin)).is_none());
    }
    assert!(sites.iter().all(|site| site.check(&Facts::default()).is_none()));
    Ok(())
}

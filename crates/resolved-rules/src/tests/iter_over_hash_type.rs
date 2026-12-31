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
fn matches_standard_hash_types_and_direct_iterators_after_reference_peeling()
-> Result<(), &'static str> {
    let source = "fn f(map: &HashMap<u8, u8>, set: HashSet<u8>, iter: HashIter) { for _ in map {} for _ in &set {} for _ in iter {} }";
    let sites = sites(source);
    assert_eq!(sites.len(), 3);
    let map_site = sites.first().ok_or("missing map loop")?;
    let map = [Fact {
        ask: map_site.ask(),
        answer: Answer::Type(Type::Reference(Box::new(Type::Adt {
            origin: Origin::Builtin,
            path: "collections::hash::map::HashMap".into(),
            arguments: Vec::new(),
        }))),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(
        sites
            .first()
            .ok_or("missing map loop")?
            .check(&map)
            .is_some()
    );
    let set = facts(
        sites.get(1).ok_or("missing set loop")?,
        "collections::hash::set::HashSet",
        Origin::Builtin,
    );
    assert!(
        sites
            .get(1)
            .ok_or("missing set loop")?
            .check(&set)
            .is_some()
    );
    let iter = facts(
        sites.get(2).ok_or("missing iterator loop")?,
        "collections::hash::map::Iter",
        Origin::Builtin,
    );
    assert!(
        sites
            .get(2)
            .ok_or("missing iterator loop")?
            .check(&iter)
            .is_some()
    );
    Ok(())
}

#[test]
fn rejects_ordered_types_wrappers_and_unknown_evidence() -> Result<(), &'static str> {
    let sites = sites("fn f(map: Map, wrapped: Wrapped) { for _ in map {} for _ in wrapped {} }");
    assert_eq!(sites.len(), 2);
    for (site, path, origin) in [
        (
            sites.first().ok_or("missing map loop")?,
            "collections::btree::map::BTreeMap",
            Origin::Builtin,
        ),
        (
            sites.get(1).ok_or("missing wrapper loop")?,
            "collections::hash::map::HashMap",
            Origin::Local,
        ),
    ] {
        assert!(site.check(&facts(site, path, origin)).is_none());
    }
    assert!(
        sites
            .iter()
            .all(|site| site.check(&Facts::default()).is_none())
    );
    Ok(())
}

#[test]
fn recognizes_each_direct_standard_hash_iterator_type() -> Result<(), &'static str> {
    let sites = sites(
        "fn f(a: A, b: B, c: C, d: D, e: E, f: F, g: G, h: H, i: I, j: J) { for _ in a {} for _ in b {} for _ in c {} for _ in d {} for _ in e {} for _ in f {} for _ in g {} for _ in h {} for _ in i {} for _ in j {} }",
    );
    let paths = [
        "collections::hash::map::HashMap",
        "collections::hash::set::HashSet",
        "collections::hash::map::Keys",
        "collections::hash::map::Values",
        "collections::hash::map::ValuesMut",
        "collections::hash::map::Iter",
        "collections::hash::map::IterMut",
        "collections::hash::map::Drain",
        "collections::hash::set::Iter",
        "collections::hash::set::Drain",
    ];
    assert_eq!(sites.len(), paths.len());
    for (site, path) in sites.iter().zip(paths) {
        assert!(site.check(&facts(site, path, Origin::Builtin)).is_some());
    }
    Ok(())
}

#[test]
fn the_candidate_covers_the_complete_for_expression() -> Result<(), &'static str> {
    let source = "fn f(map: HashMap<u8, u8>) { for (key, value) in map { let _ = (key, value); } }";
    let site = sites(source).into_iter().next().ok_or("missing loop")?;
    let loop_text = "for (key, value) in map { let _ = (key, value); }";
    let start = source.find(loop_text).ok_or("missing for expression")?;
    let end = start + loop_text.len();
    assert_eq!(u32::from(site.range.start()), start as u32);
    assert_eq!(u32::from(site.range.end()), end as u32);
    Ok(())
}

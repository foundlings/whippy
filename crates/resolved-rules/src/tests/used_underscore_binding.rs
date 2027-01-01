use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn sites(source: &str) -> Vec<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

fn facts(sites: &[Site], positive_starts: &[u32]) -> Facts {
    sites
        .iter()
        .flat_map(Site::asks)
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Holds(
                ask.want == Want::UnderscoreBindingUse && positive_starts.contains(&ask.span.start),
            ),
        })
        .collect()
}

#[test]
fn recovers_only_local_single_underscore_path_uses() {
    let source = "fn f() { let _a = 1; _a; let __b = 2; __b; let _c = 3; _c = 4; }";
    let sites = sites(source);
    assert_eq!(sites.len(), 2);
    let read = source.find("_a;").map_or(0, |offset| offset as u32);
    let facts = facts(&sites, &[read]);
    assert_eq!(
        sites
            .iter()
            .filter(|site| site.check(&facts).is_some())
            .count(),
        1
    );
}

#[test]
fn unresolved_evidence_does_not_report() {
    let source = "fn f() { let _a = 1; _a; }";
    let sites = sites(source);
    let facts = facts(&sites, &[]);
    assert!(sites.iter().all(|site| site.check(&facts).is_none()));
}

#[test]
fn lowers_written_single_underscore_field_projections() {
    let source = r#"
struct X<'a> { _x: &'a mut (u32, u32), __x: u32 }
fn f(mut c: X<'static>, mut a: X<'static>, mut b: X<'static>) {
    let mut pair = (0, 0);
    c._x;
    c._x = &mut pair;
    *c._x;
    *c._x = (0, 0);
    (*c._x).0 = 0;
    c._x.0 = 0;
    b.__x;
}
"#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    let projections = ["c._x", "c._x", "c._x", "c._x", "c._x", "c._x"];
    assert_eq!(sites.len(), projections.len());
    for (site, projection) in sites.iter().zip(projections) {
        let span = site.range();
        assert_eq!(
            source.get(usize::from(span.start())..usize::from(span.end())),
            Some(projection)
        );
    }
}

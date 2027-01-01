use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn lowers_impls_and_excludes_attributes_from_the_range() {
    let source = SourceFile::parse(
        "#[allow(clippy::fallible_impl_from)] impl From<u8> for Number { fn from(value: u8) -> Self { Self(value) } } impl Thing for Number {}",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    let Some(site) = sites.first() else {
        return;
    };
    let start = usize::from(site.range().start());
    assert!(source.to_string()[start..].starts_with("impl"));
    assert_eq!(site.ask().want, Want::FallibleFrom);
}

#[test]
fn reports_only_confirmed_worker_evidence() {
    let source = SourceFile::parse(
        "impl From<u8> for Number { fn from(value: u8) -> Self { Self(value) } }",
        Edition::Edition2024,
    );
    let site = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node));
    let Some(site) = site else {
        return;
    };
    let facts: Facts = [Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());
    assert!(site.check(&Facts::default()).is_none());
}

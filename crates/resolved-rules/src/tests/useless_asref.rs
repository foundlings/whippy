use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Type;

#[test]
fn retains_asref_calls_for_semantic_resolution() {
    let parsed = SourceFile::parse(
        "fn f(value: &str) { let _ = value.as_ref(); let _ = Custom.as_ref(); } struct Custom; impl Custom { fn as_ref(&self) -> &Self { self } }",
        Edition::Edition2024,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    let mut candidates = sites.iter();
    let reference = Type::Reference(Box::new(Type::Other));
    assert!(candidates.next().is_some_and(|site| {
        site.check(&crate::option_transform::test_facts(
            site,
            true,
            reference.clone(),
        ))
        .is_some()
    }));
    assert!(candidates.next().is_some_and(|site| {
        site.check(&crate::option_transform::test_facts(site, false, reference))
            .is_none()
    }));
}

use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Type;

#[test]
fn keeps_place_takes_out_of_the_candidate_set() {
    let parsed = SourceFile::parse(
        "struct Custom; impl Custom { fn take(self) -> Option<u8> { None } } fn make_custom() -> Custom { Custom } fn f(mut value: Option<u8>) { let _ = value.take(); let _ = Some(1).as_ref().take(); let _ = make_custom().take(); }",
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
    assert!(candidates.next().is_some_and(|site| {
        site.check(&crate::option_transform::test_facts(
            site,
            true,
            Type::Other,
        ))
        .is_some()
    }));
    assert!(candidates.next().is_some_and(|site| {
        site.check(&crate::option_transform::test_facts(
            site,
            false,
            Type::Other,
        ))
        .is_none()
    }));
}

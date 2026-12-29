use ra_ap_syntax::AstNode;
use super::LINT;
use crate::string_sites::reports;

#[test]
fn recognizes_direct_second_piece_extraction() {
    assert!(reports("s.splitn(2, ',').nth(1)", &LINT));
    assert!(reports("s.splitn(2, ',').skip(1).next()", &LINT));
    assert!(reports("s.rsplitn(2, ',').skip(1).next()", &LINT));
    assert!(!reports("s.splitn(2, ',').skip(0).next()", &LINT));
    assert!(!reports("s.splitn(3, ',').nth(1)", &LINT));
    assert!(!reports("s.splitn(2, ',').nth(0)", &LINT));
}

#[test]
fn respects_the_split_once_stabilization_version() {
    let source = ra_ap_syntax::SourceFile::parse(
        "#[clippy::msrv = \"1.51\"] fn old(s: &str) { let _ = s.splitn(2, ',').nth(1); } #[clippy::msrv = \"1.52\"] fn current(s: &str) { let _ = s.splitn(2, ',').nth(1); }",
        ra_ap_syntax::Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
}

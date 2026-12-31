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

fn indirect_reports(source: &str) -> usize {
    let parsed = ra_ap_syntax::SourceFile::parse(source, ra_ap_syntax::Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .filter(|site| site.lint.name == LINT.name)
        .count()
}

#[test]
fn recognizes_adjacent_split_iterator_extractions() {
    let source = "fn probe(s: &str) -> Option<()> {\
        let mut forward = s.splitn(2, '.');\
        let left = forward.next().unwrap();\
        let right = forward.next().unwrap();\
        let mut forward_question = s.splitn(2, '.');\
        let left = forward_question.next()?;\
        let right = forward_question.next()?;\
        let mut reverse = s.rsplitn(2, '.');\
        let right = reverse.next().unwrap();\
        let left = reverse.next().unwrap();\
        let mut reverse_question = s.rsplitn(2, '.');\
        let right = reverse_question.next()?;\
        let left = reverse_question.next()?;\
        Some(())\
    }";
    assert_eq!(indirect_reports(source), 4);
}

#[test]
fn recognizes_repeatedly_shadowed_iterator_names() {
    let source = "fn probe(s: &str) -> Option<()> {\
        let mut iter = s.splitn(2, '.');\
        let left = iter.next().unwrap();\
        let right = iter.next().unwrap();\
        let mut iter = s.rsplitn(2, '.');\
        let right = iter.next().unwrap();\
        let left = iter.next().unwrap();\
        Some(())\
    }";
    assert_eq!(indirect_reports(source), 2);
}

#[test]
fn rejects_indirect_split_boundary_cases() {
    let source = "fn probe(s: &str) -> Option<()> {\
        let mut adapted = s.splitn(2, '.').map(|part| part);\
        let left = adapted.next().unwrap();\
        let right = adapted.next().unwrap();\
        let mut extra = s.splitn(2, '.');\
        let left = extra.next().unwrap();\
        let right = extra.next().unwrap();\
        let third = extra.next().unwrap();\
        let mut interrupted = s.splitn(2, '.');\
        let left = interrupted.next().unwrap();\
        let gap = 1;\
        let right = interrupted.next().unwrap();\
        let mut wrong_limit = s.splitn(3, '.');\
        let left = wrong_limit.next().unwrap();\
        let right = wrong_limit.next().unwrap();\
        let mut mixed = s.splitn(2, '.');\
        let left = mixed.next().unwrap();\
        let right = mixed.next()?;\
        Some(())\
    }";
    assert_eq!(indirect_reports(source), 0);
}

#[test]
fn stops_at_shadow_bindings_and_checks_their_initializers_and_tail() {
    let shadow_initializer = "fn probe(s: &str) {\
        let mut iter = s.splitn(2, '.');\
        let left = iter.next().unwrap();\
        let right = iter.next().unwrap();\
        let mut iter = iter;\
        let last = iter.next();\
    }";
    let tail_use = "fn probe(s: &str) {\
        let mut iter = s.splitn(2, '.');\
        let left = iter.next().unwrap();\
        let right = iter.next().unwrap();\
        iter\
    }";
    assert_eq!(indirect_reports(shadow_initializer), 0);
    assert_eq!(indirect_reports(tail_use), 0);
}

#[test]
fn indirect_detection_respects_the_split_once_stabilization_version() {
    let source = "#[clippy::msrv = \"1.51\"] fn old(s: &str) -> Option<()> {\
        let mut iter = s.splitn(2, '.');\
        let left = iter.next().unwrap();\
        let right = iter.next().unwrap();\
        Some(())\
    }\
    #[clippy::msrv = \"1.52\"] fn current(s: &str) -> Option<()> {\
        let mut iter = s.splitn(2, '.');\
        let left = iter.next().unwrap();\
        let right = iter.next().unwrap();\
        Some(())\
    }";
    assert_eq!(indirect_reports(source), 1);
}

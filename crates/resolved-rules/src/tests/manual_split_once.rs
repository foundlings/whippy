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

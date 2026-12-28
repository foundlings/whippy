use super::LINT;
use crate::string_sites::reports;

#[test]
fn recognizes_only_standard_nonempty_split_receivers() {
    assert!(reports("s.splitn(0, ',')", &LINT));
    assert!(reports("s.rsplitn(1, ',')", &LINT));
    assert!(reports("s.splitn_mut(0, ',')", &LINT));
    assert!(reports("s.rsplitn_mut(1, ',')", &LINT));
    assert!(!reports("s.splitn(2, ',')", &LINT));
    assert!(reports("s.splitn(0, ',').count()", &LINT));
}

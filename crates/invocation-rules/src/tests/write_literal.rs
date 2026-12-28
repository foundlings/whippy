use crate::{written, write_literal::check};
use whippy_evidence::Origin;

#[test]
fn only_plain_written_literals_in_writes() {
    let hits = |text| written(text).and_then(|call| check(&call, Origin::Builtin, "core::write"));
    assert!(hits(r#"write!(target, "{{}} {x}", x = "moss")"#).is_some());
    assert!(hits(r#"write!(target, "{x:?}", x = "moss")"#).is_none());
    assert!(hits(r#"write!(target, "{0} {0}", "moss")"#).is_none());
}

use super::check;
use crate::written;
use whippy_evidence::Origin;

#[test]
fn only_the_written_format_after_the_destination() {
    let found = |source: &str, origin| {
        written(source)
            .and_then(|call| check(&call, origin, "core::writeln"))
            .is_some()
    };
    assert!(!found(
        r##"writeln!(&mut writers[0], r#""#)"##,
        Origin::Local
    ));
    assert!(found(
        r##"writeln!(&mut writers[0], r#""#,)"##,
        Origin::Builtin
    ));
    assert!(!found("writeln!(writer)", Origin::Builtin));
    assert!(!found("writeln!(writer, \"{}\", \"\")", Origin::Builtin));
}

use super::check;
use crate::written;
use whippy_evidence::Origin;

#[test]
fn complex_destination_and_trailing_line_feed() {
    let found = |source: &str, path: &str| {
        written(source)
            .and_then(|call| check(&call, Origin::Builtin, path))
            .is_some()
    };
    assert!(found(
        r#"write!(make::<A, B>(), "value {}\n", number)"#,
        "core::write"
    ));
    assert!(found("write!(out, \"raw LF\n\")", "core::write"));
    assert!(!found(r#"write!(out, "value\n{}", number)"#, "core::write"));
    assert!(!found(r#"writeln!(out, "value\n")"#, "core::writeln"));
}

#[test]
fn parses_destination_in_its_source_edition() {
    use crate::written_in_edition;
    use ra_ap_syntax::Edition;

    let diagnostic = written_in_edition(r#"write!(gen, "status\n")"#, Edition::Edition2018)
        .and_then(|call| check(&call, Origin::Builtin, "core::write"));
    assert!(diagnostic.is_some());
}

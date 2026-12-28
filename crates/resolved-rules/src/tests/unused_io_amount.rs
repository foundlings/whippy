use super::LINT;
use crate::file_options::written_sites;

#[test]
fn only_reports_the_outer_discarded_expression() {
    let source = r#"fn sample() { writer.write(b"x").expect("log"); let _ = writer.write(b"x").expect("log"); if let Ok(_) = writer.write(b"x") {} }"#;
    assert_eq!(
        written_sites(source, &LINT),
        [
            r#"writer.write(b"x").expect("log")"#,
            r#"let Ok(_) = writer.write(b"x")"#
        ]
    );
}

use super::LINT;
use crate::file_options::written_sites;

#[test]
fn diagnoses_the_later_duplicate_and_checks_the_first_value() {
    let source = r#"fn sample() { OpenOptions::new().append(true).append(false).truncate(true).open("log"); }"#;
    assert_eq!(
        written_sites(source, &LINT),
        [
            r#"append(false)"#,
            r#"OpenOptions::new().append(true).append(false).truncate(true).open("log")"#
        ]
    );
}

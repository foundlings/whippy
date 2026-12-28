use super::LINT;
use crate::file_options::written_sites;

#[test]
fn only_requests_evidence_for_non_octal_and_non_binary_literals() {
    let source = r#"fn sample() { builder.mode((600)); builder.mode(0o600); builder.mode(0b110_000_000); builder.mode(mode); Permissions::from_mode(0x180); }"#;
    assert_eq!(written_sites(source, &LINT), [r#"(600)"#, r#"0x180"#]);
}

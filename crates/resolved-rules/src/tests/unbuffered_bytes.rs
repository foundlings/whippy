use super::LINT;
use crate::file_options::written_sites;

#[test]
fn only_requests_evidence_for_zero_argument_calls() {
    let source = r#"fn sample() { reader.bytes(); reader.bytes(2); }"#;
    assert_eq!(written_sites(source, &LINT), [r#"reader.bytes()"#]);
}

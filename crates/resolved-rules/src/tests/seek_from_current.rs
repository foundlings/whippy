use super::LINT;
use crate::file_options::written_sites;

#[test]
fn requests_identity_for_literal_unsuffixed_zero() {
    let source = r#"fn sample() { reader.seek(Pos::Current(0x0)); reader.seek(Pos::Current(0i64)); reader.seek(Pos::Current(1)); }"#;
    assert_eq!(
        written_sites(source, &LINT),
        [r#"reader.seek(Pos::Current(0x0))"#]
    );
}

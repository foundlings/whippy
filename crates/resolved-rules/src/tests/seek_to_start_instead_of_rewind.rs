use super::LINT;
use crate::file_options::written_sites;

#[test]
fn highlights_the_method_when_the_result_is_discarded() {
    let source = r#"fn sample() { reader.seek(Pos::Start(0)); let _ = reader.seek(Pos::Start(0)); let value = reader.seek(Pos::Start(0)); reader.seek(Pos::Start(0))?; }"#;
    assert_eq!(written_sites(source, &LINT), [r#"seek(Pos::Start(0))"#]);
}

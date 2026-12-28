use super::LINT;
use crate::file_options::written_sites;

#[test]
fn skips_a_chain_with_an_explicit_truncate_or_an_extension() {
    let source = r#"fn sample() { File::options().create(true).open("log"); File::options().create(true).truncate(false).open("log"); File::options().create(true).extend(false).open("log"); }"#;
    assert_eq!(written_sites(source, &LINT), [r#"create(true)"#]);
}

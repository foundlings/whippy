use super::LINT;
use crate::file_options::written_sites;

#[test]
fn uses_the_dot_before_a_true_write_setter() {
    let source = r#"fn sample() { opts.write({true}).append(true).open("log"); opts.write(false).append(true).open("log"); }"#;
    assert_eq!(written_sites(source, &LINT), [r#".write({true})"#]);
}

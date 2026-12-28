use super::LINT;
use crate::file_options::written_sites;

#[test]
fn requires_literal_false() {
    let source =
        r#"fn sample() { p.set_readonly((false)); p.set_readonly(true); p.set_readonly(flag); }"#;
    assert_eq!(written_sites(source, &LINT), [r#"p.set_readonly((false))"#]);
}

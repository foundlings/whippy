use super::check;
use crate::written;
use whippy_evidence::Origin;

#[test]
fn empty_literal_in_a_resolved_newline_macro() {
    let found = |source: &str, origin, path: &str| {
        written(source)
            .and_then(|call| check(&call, origin, path))
            .is_some()
    };
    assert!(found(
        "println!(\"\" /* explicit */,)",
        Origin::Builtin,
        "std::println"
    ));
    assert!(found(r#"eprintln![""]"#, Origin::Builtin, "std::eprintln"));
    assert!(!found("println!()", Origin::Builtin, "std::println"));
    assert!(!found("println!(\"\")", Origin::Local, "local::println"));
    assert!(!found(
        "println!(concat!(\"\"))",
        Origin::Builtin,
        "std::println"
    ));
}

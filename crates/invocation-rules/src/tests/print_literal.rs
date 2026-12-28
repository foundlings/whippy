use super::check;
use crate::written;
use whippy_evidence::Origin;

#[test]
fn follows_format_positions_and_covers_eligible_arguments_once() {
    let source = r#"alias!("{{}} {last} {0} {1:?}", "first", "debug", last = 'x')"#;
    let reported = written(source)
        .and_then(|call| check(&call, Origin::Builtin, "std::println"))
        .and_then(|candidate| {
            let start = usize::from(candidate.range.start());
            let end = usize::from(candidate.range.end());
            source.get(start..end)
        });
    assert_eq!(reported, Some(r#""first", "debug", last = 'x'"#));
}

#[test]
fn skips_repeated_uses_debug_formats_and_generated_arguments() {
    let found = |source: &str| {
        written(source)
            .and_then(|call| check(&call, Origin::Builtin, "std::println"))
            .is_some()
    };
    assert!(!found(r#"println!("{0} {0:?}", "twice")"#));
    assert!(!found(r#"println!("{:8}", "wide")"#));
    assert!(!found(r#"println!("{}", concat!("g", "en"))"#));
    assert!(found(r#"println!("{:.*} {}", 1, 2.5, true)"#));
}

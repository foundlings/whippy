use super::check;
use crate::written;
use whippy_evidence::Origin;

#[test]
fn one_decoded_line_feed_at_the_end() {
    let found = |source: &str, path: &str| {
        written(source)
            .and_then(|call| check(&call, Origin::Builtin, path))
            .is_some()
    };
    assert!(found(r#"print!("{{}}\u{a}")"#, "std::print"));
    assert!(found("eprint!(r\"literal\n\")", "std::eprint"));
    assert!(!found(r##"print!(r"\n")"##, "std::print"));
    assert!(!found(r#"print!("\\n")"#, "std::print"));
    assert!(!found(r#"print!("\ntext\n")"#, "std::print"));
    assert!(!found(r#"print!("carriage\rreturn\n")"#, "std::print"));
    assert!(!found(r#"println!("text\n")"#, "std::println"));
}

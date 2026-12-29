use crate::cast_lossless::Cast;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

fn reports(text: &str, source: &str, target: &str) -> Option<bool> {
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let cast = tree
        .syntax()
        .descendants()
        .find_map(|node| Cast::lower(&node))?;
    let [source_ask, target_ask] = cast.asks();
    let facts: Facts = [
        Fact {
            ask: source_ask,
            answer: Answer::Type(Type::Integer(source.to_owned())),
            provenance: Provenance::Source,
        },
        Fact {
            ask: target_ask,
            answer: Answer::Type(Type::Integer(target.to_owned())),
            provenance: Provenance::Source,
        },
    ]
    .into_iter()
    .collect();
    Some(super::check(&cast, &facts).is_some())
}

#[test]
fn requires_abs_and_equal_signed_unsigned_widths() {
    assert_eq!(
        reports("fn f(x: i32) { let _ = x.abs() as u32; }", "i32", "u32"),
        Some(true)
    );
    assert_eq!(
        reports("fn f(x: i32) { let _ = x.abs() as u64; }", "i32", "u64"),
        Some(false)
    );
    assert_eq!(
        reports("fn f(x: i32) { let _ = x as u32; }", "i32", "u32"),
        Some(false)
    );
}

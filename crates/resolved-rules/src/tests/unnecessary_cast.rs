use crate::cast_lossless::Cast;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

fn reports(text: &str, source: Type, target: Type) -> Option<bool> {
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let cast = tree
        .syntax()
        .descendants()
        .find_map(|node| Cast::lower(&node))?;
    let [source_ask, target_ask] = cast.asks();
    let facts: Facts = [
        Fact {
            ask: source_ask,
            answer: Answer::Type(source),
            provenance: Provenance::Source,
        },
        Fact {
            ask: target_ask,
            answer: Answer::Type(target),
            provenance: Provenance::Source,
        },
    ]
    .into_iter()
    .collect();
    Some(super::check(&cast, &facts).is_some())
}

#[test]
fn reports_equal_primitive_casts_and_keeps_different_or_aliased_targets() {
    assert_eq!(
        reports(
            "fn f() { let _ = 1i32 as i32; }",
            Type::Integer("i32".to_owned()),
            Type::Integer("i32".to_owned()),
        ),
        Some(true)
    );
    assert_eq!(
        reports(
            "fn f() { let _ = 1i32 as u32; }",
            Type::Integer("i32".to_owned()),
            Type::Integer("u32".to_owned()),
        ),
        Some(false)
    );
    assert_eq!(
        reports(
            "type Alias = i32; fn f() { let _ = 1i32 as Alias; }",
            Type::Integer("i32".to_owned()),
            Type::Integer("i32".to_owned()),
        ),
        Some(false)
    );
    assert_eq!(
        reports(
            "fn f(value: i32) { let _ = value as i32; }",
            Type::Integer("i32".to_owned()),
            Type::Integer("i32".to_owned()),
        ),
        Some(false)
    );
    assert_eq!(
        reports(
            "mod source { fn value() -> i32 { 1 } } fn f() { let _ = source::value() as i32; }",
            Type::Integer("i32".to_owned()),
            Type::Integer("i32".to_owned()),
        ),
        Some(false)
    );
}

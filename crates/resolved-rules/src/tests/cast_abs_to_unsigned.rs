use crate::cast_lossless::Cast;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

fn reported(text: &str, source: &str, target: &str) -> Result<Option<String>, &'static str> {
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let cast = tree
        .syntax()
        .descendants()
        .find_map(|node| Cast::lower(&node))
        .ok_or("missing cast")?;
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
    Ok(super::check(&cast, &facts, None, None)
        .map(|(candidate, _)| tree.syntax().text().slice(candidate.range).to_string()))
}

#[test]
fn only_equal_widths_remove_the_cast() -> Result<(), &'static str> {
    for (source, target, span) in [
        ("i32", "u32", "x.abs() as u32"),
        ("i32", "u64", "x.abs()"),
        ("i64", "u8", "x.abs()"),
        ("isize", "usize", "x.abs() as usize"),
        ("i64", "usize", "x.abs()"),
        ("isize", "u64", "x.abs()"),
    ] {
        let text = format!("fn f(x: {source}) {{ let _ = x.abs() as {target}; }}");
        assert_eq!(
            reported(&text, source, target)?.as_deref(),
            Some(span),
            "{text}"
        );
    }
    Ok(())
}

#[test]
fn requires_a_signed_abs_call_and_unsigned_target() {
    assert_eq!(
        reported("fn f(x: i32) { let _ = x as u32; }", "i32", "u32"),
        Ok(None)
    );
    assert_eq!(
        reported("fn f(x: i32) { let _ = x.abs() as i64; }", "i32", "i64"),
        Ok(None)
    );
}

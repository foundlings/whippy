use super::check;
use crate::cast_lossless::Cast;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

fn reports(source_type: Type, target_type: Type) -> Result<bool, String> {
    let tree =
        SourceFile::parse("fn f() { let _ = source as target; }", Edition::Edition2024).tree();
    let cast = tree
        .syntax()
        .descendants()
        .find_map(|node| Cast::lower(&node))
        .ok_or_else(|| "no cast site".to_owned())?;
    let [source, target] = cast.asks();
    let facts = [
        Fact {
            ask: source,
            provenance: Provenance::Source,
            answer: Answer::Type(source_type),
        },
        Fact {
            ask: target,
            provenance: Provenance::Source,
            answer: Answer::Type(target_type),
        },
    ]
    .into_iter()
    .collect::<Facts>();
    let native = check(&cast, &facts, whippy_evidence::CastModel::Values).is_some();
    assert_eq!(
        native,
        check(&cast, &facts, whippy_evidence::CastModel::Clippy).is_some()
    );
    Ok(native)
}

#[test]
fn reports_only_the_requested_float_narrowing_shapes() -> Result<(), String> {
    assert!(reports(
        Type::Float("f32".into()),
        Type::Integer("i32".into())
    )?);
    assert!(reports(
        Type::Float("f64".into()),
        Type::Integer("usize".into())
    )?);
    assert!(reports(
        Type::Float("f64".into()),
        Type::Float("f32".into())
    )?);
    assert!(!reports(
        Type::Float("f32".into()),
        Type::Float("f64".into())
    )?);
    assert!(!reports(
        Type::Float("f32".into()),
        Type::Float("f32".into())
    )?);
    assert!(!reports(
        Type::Integer("i32".into()),
        Type::Integer("i8".into())
    )?);
    Ok(())
}

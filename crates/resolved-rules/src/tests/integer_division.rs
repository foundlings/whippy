use super::Division;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type};

fn reports(left_type: Type, right_type: Type) -> Result<bool, String> {
    let tree = SourceFile::parse("fn f() { let _ = left / right; }", Edition::Edition2024).tree();
    let division = tree
        .syntax()
        .descendants()
        .find_map(|node| Division::lower(&node))
        .ok_or_else(|| "no division site".to_owned())?;
    let [left, right] = division.asks();
    let facts = [
        Fact {
            ask: left,
            provenance: Provenance::Source,
            answer: Answer::Type(left_type),
        },
        Fact {
            ask: right,
            provenance: Provenance::Source,
            answer: Answer::Type(right_type),
        },
    ]
    .into_iter()
    .collect::<Facts>();
    Ok(division.check(&facts).is_some())
}

#[test]
fn reports_primitive_integer_and_standard_nonzero_divisors_only() -> Result<(), String> {
    assert!(reports(
        Type::Integer("i32".into()),
        Type::Integer("u8".into())
    )?);
    assert!(reports(
        Type::Integer("u32".into()),
        Type::Adt {
            origin: Origin::Builtin,
            path: "num::nonzero::NonZero".into(),
            arguments: vec![Type::Integer("u32".into())],
        }
    )?);
    assert!(!reports(
        Type::Float("f64".into()),
        Type::Float("f64".into())
    )?);
    assert!(!reports(
        Type::Integer("i32".into()),
        Type::Adt {
            origin: Origin::Local,
            path: "crate::Custom".into(),
            arguments: vec![],
        }
    )?);
    assert!(!reports(
        Type::Integer("u32".into()),
        Type::Adt {
            origin: Origin::Dependency,
            path: "example::num::nonzero::NonZero".into(),
            arguments: vec![Type::Integer("u32".into())],
        }
    )?);
    assert!(!reports(
        Type::Reference(Box::new(Type::Integer("i32".into()))),
        Type::Reference(Box::new(Type::Integer("i32".into())))
    )?);
    Ok(())
}

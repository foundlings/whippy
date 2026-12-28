use super::Remainder;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Constant, Fact, Facts, Origin, Provenance, Type};

fn reports(left_type: Type, right_type: Type, value: Constant) -> Option<&'static str> {
    let text = "fn f() { let _ = (operand % divisor); }";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| Remainder::lower(&node))?;
    assert_eq!(
        tree.syntax().text().slice(site.range).to_string(),
        "(operand % divisor)"
    );
    let mut questions = site.asks();
    let left = questions.next()?;
    let right = questions.next()?;
    let divisor = questions.next()?;
    assert!(questions.next().is_none());
    let facts: Facts = [
        (left, Answer::Type(left_type)),
        (right, Answer::Type(right_type)),
        (divisor, Answer::Constant(value)),
    ]
    .into_iter()
    .map(|(ask, answer)| Fact {
        ask,
        answer,
        provenance: Provenance::Source,
    })
    .collect();
    site.check(&facts).map(|candidate| candidate.message)
}

#[test]
fn only_proven_primitive_operands_and_unit_divisors_report() {
    let signed = || Type::Integer("i32".to_owned());
    let unsigned = || Type::Integer("u32".to_owned());
    let custom = Type::Adt {
        origin: Origin::Local,
        path: "crate::Custom".to_owned(),
        arguments: vec![],
    };
    assert!(reports(signed(), signed(), Constant::Integer(-1)).is_some());
    assert!(
        reports(
            Type::Reference(Box::new(signed())),
            signed(),
            Constant::Integer(-1)
        )
        .is_some()
    );
    assert!(reports(unsigned(), unsigned(), Constant::Integer(1)).is_some());
    assert_eq!(reports(signed(), signed(), Constant::Integer(1)), None);
    assert_eq!(reports(unsigned(), unsigned(), Constant::Integer(-1)), None);
    assert_eq!(reports(custom, signed(), Constant::Integer(-1)), None);
    assert_eq!(
        reports(
            signed(),
            Type::Reference(Box::new(signed())),
            Constant::Integer(-1)
        ),
        None
    );
    assert_eq!(reports(unsigned(), unsigned(), Constant::Runtime), None);
    assert_eq!(reports(unsigned(), unsigned(), Constant::Integer(2)), None);
}

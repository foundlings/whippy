use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

fn reports(source: &str, left_type: &str, right_type: &str) -> Option<&'static str> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let site = tree.syntax().descendants().find_map(|node| {
        let binary = ast::BinExpr::cast(node)?;
        let op = binary.op_kind()?;
        if !matches!(
            op,
            ast::BinaryOp::ArithOp(ast::ArithOp::Rem)
                | ast::BinaryOp::Assignment {
                    op: Some(ast::ArithOp::Rem)
                }
        ) {
            return None;
        }
        let lhs = binary.lhs()?;
        let rhs = binary.rhs()?;
        Some(Site::lower(&binary, &lhs, &rhs))
    })?;
    let mut asks = site.asks().into_iter();
    let left = asks.next()?;
    let right = asks.next()?;
    let facts: Facts = [(left, left_type), (right, right_type)]
        .into_iter()
        .map(|(ask, name)| Fact {
            ask,
            answer: Answer::Type(Type::Float(name.to_owned())),
            provenance: Provenance::Source,
        })
        .collect();
    site.check(&facts, false).map(|candidate| candidate.message)
}

#[test]
fn reports_runtime_remainders_for_matching_extended_float_types() {
    for width in ["f16", "f128"] {
        let source = format!("fn f(left: {width}, right: {width}) {{ let _ = left % right; }}");
        assert_eq!(
            reports(&source, width, width),
            Some("you are using modulo operator on types that might have different signs")
        );
        let source = format!(
            "fn f(left: {width}, right: {width}) {{ let mut left = left; left %= right; }}"
        );
        assert_eq!(
            reports(&source, width, width),
            Some("you are using modulo operator on types that might have different signs")
        );
    }
}

#[test]
fn rejects_mismatched_and_non_extended_float_types() {
    assert_eq!(
        reports(
            "fn f(left: f16, right: f128) { let _ = left % right; }",
            "f16",
            "f128"
        ),
        None
    );
    assert_eq!(
        reports(
            "fn f(left: f32, right: f32) { let _ = left % right; }",
            "f32",
            "f32"
        ),
        Some("you are using modulo operator on types that might have different signs")
    );
}

#[test]
fn extended_float_literal_signs_are_not_approximated() {
    assert_eq!(
        reports("fn f() { let _ = -1.0f16 % 1.0f16; }", "f16", "f16"),
        Some("you are using modulo operator on types that might have different signs")
    );
}

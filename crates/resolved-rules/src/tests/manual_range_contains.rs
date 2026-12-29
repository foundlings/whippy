use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Constant, Fact, Facts, Provenance, Type, Want};

fn lower(expression: &str) -> Option<(Site, String)> {
    let source = format!("fn f(x: i32, y: i32) {{ let _ = {expression}; }}");
    let site = SourceFile::parse(&source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .find(|binary| {
            binary.op_kind()
                == Some(ra_ap_syntax::ast::BinaryOp::LogicOp(
                    ra_ap_syntax::ast::LogicOp::And,
                ))
        })
        .and_then(|binary| Some((binary.lhs()?, binary.rhs()?, binary.syntax().text_range())))
        .and_then(|(left, right, range)| Site::lower(left, right, range, true))?;
    Some((site, source))
}

fn reports(expression: &str) -> bool {
    let Some((site, source)) = lower(expression) else {
        return false;
    };
    let facts = site
        .asks()
        .into_iter()
        .map(|ask| {
            let answer = if ask.want == Want::Type {
                Answer::Type(Type::Integer("i32".to_owned()))
            } else if ask.want == Want::DirectConstant {
                source
                    .get(
                        usize::from(ra_ap_syntax::TextSize::from(ask.span.start))
                            ..usize::from(ra_ap_syntax::TextSize::from(ask.span.end)),
                    )
                    .and_then(|text| text.parse::<i128>().ok())
                    .map_or(Answer::Constant(Constant::Runtime), |value| {
                        Answer::Constant(Constant::Integer(value))
                    })
            } else {
                Answer::Constant(Constant::Unknown)
            };
            Fact {
                ask,
                provenance: Provenance::Source,
                answer,
            }
        })
        .collect::<Facts>();
    site.check(&facts).is_some()
}

#[test]
fn requires_ordered_bounds_on_the_same_value() {
    assert!(reports("x >= 1 && x < 9"));
    assert!(lower("x >= 9 && x < 1").is_some());
    assert!(!reports("x >= 9 && x < 1"));
    assert!(lower("x >= 1 && y < 9").is_none());
}

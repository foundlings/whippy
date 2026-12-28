use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasAttrs};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::enum_clike_unportable_variant",
    groups: &["clippy::correctness", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Deny,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> impl Iterator<Item = Candidate> + use<> {
    let enumeration = ast::Enum::cast(node.clone());
    enumeration
        .into_iter()
        .flat_map(|enumeration| enumeration.variant_list())
        .flat_map(|variants| variants.variants())
        .filter_map(|variant| {
            let expression = variant.syntax().children().find_map(ast::Expr::cast)?;
            let repr = enumeration_repr(node);
            let should_report = is_unportable(&expression, repr)?;
            should_report.then_some(Candidate {
                lint: &LINT,
                range: variant.syntax().text_range(),
                message: "C-like enum variant discriminant is not portable to 32-bit targets",
            })
        })
        .collect::<Vec<_>>()
        .into_iter()
}

fn is_unportable(expression: &ast::Expr, repr: Option<&str>) -> Option<bool> {
    let negative = match expression {
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind()? == ast::UnaryOp::Neg => true,
        ast::Expr::Literal(_) => false,
        _ => return None,
    };
    let literal = if negative {
        let ast::Expr::PrefixExpr(prefix) = expression else {
            return None;
        };
        prefix.expr()?
    } else {
        expression.clone()
    };
    let ast::Expr::Literal(literal) = literal else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    let Ok(value) = number.value() else {
        return None;
    };
    Some(match repr {
        Some("usize") => !negative && value > u128::from(u32::MAX),
        Some("isize") | None => {
            value
                > if negative {
                    2_147_483_648u128
                } else {
                    2_147_483_647u128
                }
        },
        Some(_) => false,
    })
}

fn enumeration_repr(node: &SyntaxNode) -> Option<&'static str> {
    let enumeration = ast::Enum::cast(node.clone())?;
    for attribute in enumeration.attrs() {
        let text = attribute.syntax().text().to_string();
        if text.starts_with("#[repr(") {
            if text.contains("usize") {
                return Some("usize");
            }
            if text.contains("isize") {
                return Some("isize");
            }
            return Some("other");
        }
    }
    None
}

#[cfg(test)]
#[path = "tests/enum_clike_unportable_variant.rs"]
mod tests;

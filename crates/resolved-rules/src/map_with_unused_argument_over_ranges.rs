use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList, HasName, RangeItem},
};
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::map_with_unused_argument_over_ranges",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

/// Find map calls over a bounded integer range with an unused closure parameter.
#[must_use]
pub fn lower(
    call: &ast::MethodCallExpr,
    supports_repeat_with: impl FnOnce() -> bool,
) -> Option<(Candidate, Vec<crate::SourceEdit>)> {
    if call.name_ref()?.text() != "map" {
        return None;
    }
    let ast::Expr::RangeExpr(range) = ungroup(call.receiver()?)? else {
        return None;
    };
    let start = integer_literal(range.start()?)?;
    let end_expr = ungroup(range.end()?)?;
    let count = match integer_literal(end_expr.clone()) {
        Some(end) => {
            if end < start {
                "0".to_owned()
            } else {
                let difference = end - start;
                if range.op_kind()? == ast::RangeOp::Inclusive {
                    difference.checked_add(1)?.to_string()
                } else {
                    difference.to_string()
                }
            }
        },
        None => {
            let end = match &end_expr {
                ast::Expr::CallExpr(call) if call.arg_list()?.args().next().is_none() => {
                    end_expr.syntax().text().to_string()
                },
                ast::Expr::MacroExpr(_) => end_expr.syntax().text().to_string(),
                ast::Expr::PathExpr(path) if path.path()?.as_single_name_ref().is_some() => {
                    end_expr.syntax().text().to_string()
                },
                ast::Expr::BinExpr(binary)
                    if binary.op_kind() == Some(ast::BinaryOp::ArithOp(ast::ArithOp::Shl)) =>
                {
                    integer_literal(binary.lhs()?)?;
                    integer_literal(binary.rhs()?)?;
                    format!("({})", end_expr.syntax().text())
                },
                _ => return None,
            };
            match (range.op_kind()?, start) {
                (ast::RangeOp::Exclusive, 0) => end,
                (ast::RangeOp::Exclusive, lower) => format!("{end} - {lower}"),
                (ast::RangeOp::Inclusive, 0) => format!("{end} + 1"),
                (ast::RangeOp::Inclusive, lower) => format!("{end} - {}", lower - 1),
            }
        },
    };
    let mut arguments = call.arg_list()?.args();
    let ast::Expr::ClosureExpr(closure) = ungroup(arguments.next()?)? else {
        return None;
    };
    if arguments.next().is_some()
        || closure.async_token().is_some()
        || closure.gen_token().is_some()
        || closure.param_list()?.params().count() != 1
    {
        return None;
    }
    let parameter = closure.param_list()?.params().next()?;
    let body = ungroup(closure.body()?)?;
    let name = match parameter.pat()? {
        ast::Pat::WildcardPat(_) => None,
        ast::Pat::IdentPat(binding)
            if binding.mut_token().is_none()
                && binding.ref_token().is_none()
                && binding.pat().is_none() =>
        {
            Some(binding.name()?.text().to_string())
        },
        _ => return None,
    };
    if name
        .as_ref()
        .is_some_and(|name| contains_identifier(&body.syntax().text().to_string(), name))
    {
        return None;
    }
    if !matches!(body, ast::Expr::Literal(_)) && !supports_repeat_with() {
        return None;
    }
    let mut edits = Vec::new();
    if let ast::Expr::CallExpr(lazy_call) = body
        && lazy_call.arg_list()?.args().next().is_none()
    {
        edits = vec![
            crate::SourceEdit {
                range: TextRange::new(
                    call.receiver()?.syntax().text_range().start(),
                    call.name_ref()?.syntax().text_range().end(),
                ),
                replacement: "std::iter::repeat_with".to_owned(),
            },
            crate::SourceEdit {
                range: parameter.syntax().text_range(),
                replacement: String::new(),
            },
            crate::SourceEdit {
                range: TextRange::empty(call.syntax().text_range().end()),
                replacement: format!(".take({count})"),
            },
        ];
    }
    Some((
        Candidate {
            lint: &LINT,
            range: call.syntax().text_range(),
            message: "map of a closure that does not depend on its parameter over a range",
        },
        edits,
    ))
}

fn contains_identifier(text: &str, name: &str) -> bool {
    let name = name.strip_prefix("r#").unwrap_or(name);
    text.split(|ch: char| ch != '_' && !ch.is_alphanumeric())
        .any(|word| word == name)
}

fn integer_literal(expression: ast::Expr) -> Option<u128> {
    let ast::Expr::Literal(literal) = ungroup(expression)? else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    number.value().ok()
}

fn ungroup(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expression {
        expression = paren.expr()?;
    }
    Some(expression)
}

#[cfg(test)]
#[path = "tests/map_with_unused_argument_over_ranges.rs"]
mod tests;

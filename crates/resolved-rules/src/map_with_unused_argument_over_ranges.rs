use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList, HasName, RangeItem},
};
use text_size::TextRange;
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
    let start_expr = ungroup(range.start()?)?;
    let start = integer_literal(start_expr.clone())?;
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
        }
        None => {
            if !supported_dynamic_upper(&end_expr, start, call) {
                return None;
            }
            let end = end_expr.syntax().text().to_string();
            match (range.op_kind()?, start) {
                (ast::RangeOp::Exclusive, 0) => end,
                (ast::RangeOp::Exclusive, lower) => format!("{end} - {lower}"),
                (ast::RangeOp::Inclusive, 0) => format!("{end} + 1"),
                (ast::RangeOp::Inclusive, lower) => format!("{end} - {}", lower - 1),
            }
        }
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
                && binding.pat().is_none() => Some(binding.name()?.text().to_string()),
        _ => return None,
    };
    if name.as_ref().is_some_and(|name| contains_identifier(&body.syntax().text().to_string(), name)) {
        return None;
    }
    if !matches!(body, ast::Expr::Literal(_)) && !supports_repeat_with() {
        return None;
    }
    let mut edits = Vec::new();
    if let ast::Expr::CallExpr(lazy_call) = body {
        if lazy_call.arg_list()?.args().next().is_some() {
            return None;
        }
        edits = vec![
            crate::SourceEdit {
                range: TextRange::new(call.receiver()?.syntax().text_range().start(), call.name_ref()?.syntax().text_range().end()),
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
    Some((Candidate {
        lint: &LINT,
        range: call.syntax().text_range(),
        message: "map of a closure that does not depend on its parameter over a range",
    }, edits))
}

fn supported_dynamic_upper(expression: &ast::Expr, lower: u128, call: &ast::MethodCallExpr) -> bool {
    match expression {
        ast::Expr::CallExpr(call_expr) => call_expr.arg_list().is_some_and(|args| args.args().next().is_none()),
        ast::Expr::MacroExpr(_) => true,
        ast::Expr::BinExpr(binary) if binary.op_kind() == Some(ast::BinaryOp::Shl) => {
            integer_literal(binary.rhs().and_then(ungroup).unwrap_or_else(|| expression.clone())).is_some()
                && binary.lhs().is_some()
        }
        ast::Expr::PathExpr(path) => {
            let Some(segment) = path.path().and_then(|path| path.segment()) else { return false; };
            let name = segment.name_ref().map(|name| name.text().to_string());
            name.is_some_and(|name| {
                call.syntax().ancestors().last().is_some_and(|root| {
                    root.descendants().filter_map(ast::LetStmt::cast).any(|statement| {
                        statement.syntax().text_range().start() < call.syntax().text_range().start()
                            && matches!(statement.pat(), Some(ast::Pat::IdentPat(pattern)) if pattern.name().is_some_and(|ident| ident.text() == name))
                    })
                })
            })
        }
        _ => lower == 0 && matches!(expression, ast::Expr::Literal(_)),
    }
}

fn contains_identifier(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(start, _)| {
        let before = text[..start].chars().next_back();
        let after = text[start + name.len()..].chars().next();
        !before.is_some_and(|character| character == '_' || character.is_alphanumeric())
            && !after.is_some_and(|character| character == '_' || character.is_alphanumeric())
    })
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

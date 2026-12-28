use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::inline_always",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(attr: &ast::Attr) -> Option<Candidate> {
    let (name, tree) = attr.as_simple_call()?;
    if name != "inline" {
        return None;
    }
    let mut arguments = crate::attribute_arguments::split(&tree);
    let first = arguments.next()?;
    if !matches!(first.as_slice(), [arg] if arg.as_token().is_some_and(|token| token.text() == "always"))
        || arguments.next().is_some()
    {
        return None;
    }
    let function = ast::Fn::cast(attr.syntax().parent()?)?;
    if ast::ExternItemList::can_cast(function.syntax().parent()?.kind())
        || function
            .body()
            .and_then(|body| body.stmt_list())
            .as_ref()
            .is_some_and(trivial)
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: attr.syntax().text_range(),
        message: "use of `#[inline(always)]` on a function",
    })
}

fn trivial(body: &ast::StmtList) -> bool {
    let mut statements = body.statements();
    let expression = match (statements.next(), body.tail_expr()) {
        (None, None) => return true,
        (None, Some(expression)) => expression,
        (Some(ast::Stmt::ExprStmt(statement)), None) if statements.next().is_none() => {
            let Some(expression) = statement.expr() else {
                return false;
            };
            expression
        },
        (Some(ast::Stmt::ExprStmt(_) | ast::Stmt::LetStmt(_) | ast::Stmt::Item(_)), _) => {
            return false;
        },
    };
    trivial_expression(&expression)
}

fn trivial_expression(expression: &ast::Expr) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only these direct expressions are treated as no-op or panicking bodies"
    )]
    match expression {
        ast::Expr::BlockExpr(block) => block.stmt_list().as_ref().is_some_and(trivial),
        ast::Expr::ParenExpr(paren) => paren.expr().as_ref().is_some_and(trivial_expression),
        ast::Expr::ReturnExpr(returning) => {
            returning.expr().as_ref().is_none_or(trivial_expression)
        },
        ast::Expr::MacroExpr(expression) => expression
            .macro_call()
            .and_then(|call| call.path())
            .is_some_and(|path| {
                ["panic", "unreachable"].into_iter().any(|name| {
                    crate::spelling(path.syntax(), &[name])
                        || ["std", "core"].into_iter().any(|prefix| {
                            crate::spelling(path.syntax(), &[prefix, "::", name])
                                || crate::spelling(path.syntax(), &["::", prefix, "::", name])
                        })
                })
            }),
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/inline_always.rs"]
mod tests;

use ra_ap_syntax::{SyntaxNode, ast, AstNode, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

static LINT: Lint<'static> = Lint {
    name: "clippy::as_conversions",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let cast = ast::CastExpr::cast(node.clone())?;
    (!rewritten(&cast)).then(|| Candidate {
        lint: &LINT,
        range: written(node).text_range(),
        message: "using a potentially dangerous silent as conversion",
    })
}

/// The compiler gives a parenthesised expression the parentheses' span.
fn written(node: &SyntaxNode) -> SyntaxNode {
    node.ancestors()
        .skip(1)
        .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
        .last()
        .unwrap_or_else(|| node.clone())
}

/// `async_trait` renames `self` in the methods it rewrites, so Clippy takes an
/// expression that starts there for macro output and says nothing.
fn rewritten(cast: &ast::CastExpr) -> bool {
    starts_at_self(cast.expr()) && under_async_trait(cast.syntax())
}

/// The leftmost operand. A prefix operator is written by the caller and ends
/// the search.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other expression starts with a token of its own, a new kind too"
)]
fn starts_at_self(expression: Option<ast::Expr>) -> bool {
    let mut next = expression;
    while let Some(current) = next {
        next = match current {
            ast::Expr::ParenExpr(inner) => inner.expr(),
            ast::Expr::FieldExpr(inner) => inner.expr(),
            ast::Expr::MethodCallExpr(inner) => inner.receiver(),
            ast::Expr::CallExpr(inner) => inner.expr(),
            ast::Expr::CastExpr(inner) => inner.expr(),
            ast::Expr::IndexExpr(inner) => inner.base(),
            ast::Expr::TryExpr(inner) => inner.expr(),
            ast::Expr::AwaitExpr(inner) => inner.expr(),
            ast::Expr::BinExpr(inner) => inner.lhs(),
            ast::Expr::PathExpr(path) => return path.syntax().text() == "self",
            _other => return false,
        };
    }
    false
}

/// Whether the nearest function is an `async fn` of an `async_trait` item.
fn under_async_trait(node: &SyntaxNode) -> bool {
    let Some(function) = node.ancestors().find_map(ast::Fn::cast) else {
        return false;
    };
    function.async_token().is_some()
        && function
            .syntax()
            .ancestors()
            .filter_map(ast::Item::cast)
            .filter(|item| matches!(item, ast::Item::Impl(_) | ast::Item::Trait(_)))
            .any(|item| {
                item.attrs().any(|attribute| {
                    attribute
                        .path()
                        .and_then(|path| path.segment())
                        .and_then(|segment| segment.name_ref())
                        .is_some_and(|name| name.text() == "async_trait")
                })
            })
}

#[cfg(test)]
#[path = "tests/as_conversions.rs"]
mod tests;

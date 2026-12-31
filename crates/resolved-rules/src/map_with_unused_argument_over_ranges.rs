use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList, RangeItem},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::map_with_unused_argument_over_ranges",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

/// Find map calls over a direct, bounded integer range with a wildcard callback parameter.
#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Candidate> {
    if call.name_ref()?.text() != "map" {
        return None;
    }
    let ast::Expr::RangeExpr(range) = ungroup(call.receiver()?)? else {
        return None;
    };
    integer_literal(range.start()?)?;
    integer_literal(range.end()?)?;
    let mut arguments = call.arg_list()?.args();
    let ast::Expr::ClosureExpr(closure) = ungroup(arguments.next()?)? else {
        return None;
    };
    if arguments.next().is_some()
        || closure.async_token().is_some()
        || closure.gen_token().is_some()
        || closure.param_list()?.params().count() != 1
        || !matches!(
            closure.param_list()?.params().next()?.pat()?,
            ast::Pat::WildcardPat(_)
        )
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: call.syntax().text_range(),
        message: "map of a closure that does not depend on its parameter over a range",
    })
}

fn integer_literal(expression: ast::Expr) -> Option<()> {
    let ast::Expr::Literal(literal) = ungroup(expression)? else {
        return None;
    };
    matches!(literal.kind(), ast::LiteralKind::IntNumber(_)).then_some(())
}

fn ungroup(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expression {
        expression = paren.expr()?;
    }
    Some(expression)
}

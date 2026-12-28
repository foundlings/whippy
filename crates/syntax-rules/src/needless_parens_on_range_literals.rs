use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, RangeItem},
};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_parens_on_range_literals",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub fn check(node: &SyntaxNode) -> impl Iterator<Item = Candidate> + use<> {
    ast::RangeExpr::cast(node.clone())
        .into_iter()
        .flat_map(|range| {
            [
                endpoint(range.start(), Endpoint::Start),
                endpoint(range.end(), Endpoint::End),
            ]
        })
        .flatten()
}

#[derive(Clone, Copy)]
enum Endpoint {
    Start,
    End,
}

fn endpoint(expression: Option<ast::Expr>, endpoint: Endpoint) -> Option<Candidate> {
    let ast::Expr::ParenExpr(paren) = expression? else {
        return None;
    };
    let mut inner = paren.expr()?;
    while let ast::Expr::ParenExpr(paren) = inner {
        inner = paren.expr()?;
    }
    let ast::Expr::Literal(literal) = inner else {
        return None;
    };
    if matches!(endpoint, Endpoint::Start)
        && matches!(literal.kind(), ast::LiteralKind::FloatNumber(number) if number.suffix().is_none())
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(paren.syntax())?,
        message: "needless parenthesis on range literals can be removed",
    })
}

#[cfg(test)]
#[path = "tests/needless_parens_on_range_literals.rs"]
mod tests;

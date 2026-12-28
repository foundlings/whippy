//! Detect direct mutation of a mutable name used as a for-range endpoint.
use ra_ap_syntax::ast::RangeItem as _;
use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{HasLoopBody, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::mut_range_bound",
    groups: &["clippy::suspicious", "clippy::default"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    let Some(loop_expr) = ast::ForExpr::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(body) = loop_expr.loop_body() else {
        return Vec::new();
    };
    let Some(iterable) = node
        .children()
        .filter_map(ast::Expr::cast)
        .find(|child| child.syntax() != body.syntax())
    else {
        return Vec::new();
    };
    let Some(range) = ast::RangeExpr::cast(iterable.syntax().clone()) else {
        return Vec::new();
    };
    let Some(function) = node.ancestors().find_map(ast::Fn::cast) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for bound in [range.start(), range.end()].into_iter().flatten() {
        let Some(path) = ast::PathExpr::cast(bound.syntax().clone()) else {
            continue;
        };
        let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
            continue;
        };
        let spelling = name.text();
        let bindings: Vec<_> = function
            .syntax()
            .descendants()
            .filter_map(ast::IdentPat::cast)
            .filter(|pattern| pattern.name().is_some_and(|name| name.text() == spelling))
            .collect();
        if bindings.len() != 1
            || bindings
                .first()
                .is_none_or(|binding| binding.mut_token().is_none())
        {
            continue;
        }
        for mutation in body.syntax().descendants().filter_map(ast::BinExpr::cast) {
            let Some(lhs) = mutation.lhs() else {
                continue;
            };
            let Some(operator) = mutation.op_token() else {
                continue;
            };
            if lhs.syntax().text().to_string() == spelling
                && matches!(
                    operator.text(),
                    "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "&=" | "|=" | "^=" | "<<=" | ">>="
                )
                && !immediately_followed_by_break(mutation.syntax())
            {
                result.push(Candidate {
                    lint: &LINT,
                    range: mutation.syntax().text_range(),
                    message: "attempt to mutate range bound within loop",
                });
            }
        }
        for borrow in body.syntax().descendants().filter_map(ast::RefExpr::cast) {
            if borrow.mut_token().is_some()
                && borrow
                    .expr()
                    .is_some_and(|place| place.syntax().text().to_string() == spelling)
                && !immediately_followed_by_break(borrow.syntax())
            {
                result.push(Candidate {
                    lint: &LINT,
                    range: borrow.syntax().text_range(),
                    message: "attempt to mutate range bound within loop",
                });
            }
        }
    }
    result
}

fn immediately_followed_by_break(site: &SyntaxNode) -> bool {
    let Some(list) = site.ancestors().find_map(ast::StmtList::cast) else {
        return false;
    };
    let statements: Vec<_> = list.statements().collect();
    statements.windows(2).any(|pair| {
        let [current, next] = pair else {
            return false;
        };
        let current_range = current.syntax().text_range();
        let site_range = site.text_range();
        current_range.start() <= site_range.start()
            && site_range.end() <= current_range.end()
            && matches!(next, ast::Stmt::ExprStmt(statement)
                if statement.expr().is_some_and(|expression| ast::BreakExpr::can_cast(expression.syntax().kind())))
    })
}

#[cfg(test)]
#[path = "tests/mut_range_bound.rs"]
mod tests;

use ra_ap_syntax::{
    AstNode, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_range_loop",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let loop_expr = ast::ForExpr::cast(node.clone())?;
    let pattern = loop_expr.pat()?.syntax().text().to_string();
    let Some(range) = loop_expr
        .syntax()
        .children()
        .filter_map(ast::RangeExpr::cast)
        .next()
    else {
        return None;
    };
    let mut range_parts = range.syntax().children().filter_map(ast::Expr::cast);
    if range_parts.next()?.syntax().text().to_string() != "0" {
        return None;
    }
    let ast::Expr::MethodCallExpr(end) = range_parts.next()? else {
        return None;
    };
    if end.name_ref()?.text() != "len" || end.arg_list()?.args().next().is_some() {
        return None;
    }
    if !matches!(end.receiver()?, ast::Expr::PathExpr(_)) {
        return None;
    }
    if crate::manual_memcpy::check(node).is_some() {
        return None;
    }
    let body = loop_expr
        .syntax()
        .children()
        .filter_map(ast::BlockExpr::cast)
        .next()?;
    if body
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .filter(|assignment| {
            assignment
                .op_token()
                .is_some_and(|operator| operator.text() == "=")
        })
        .any(|assignment| {
            let Some(left) = assignment
                .lhs()
                .and_then(|expr| ast::IndexExpr::cast(expr.syntax().clone()))
            else {
                return false;
            };
            let Some(right) = assignment
                .rhs()
                .and_then(|expr| ast::IndexExpr::cast(expr.syntax().clone()))
            else {
                return false;
            };
            let Some((_, left_index)) = index_parts(&left) else {
                return false;
            };
            let Some((_, right_index)) = index_parts(&right) else {
                return false;
            };
            uses_binding(&left_index, &pattern) || uses_binding(&right_index, &pattern)
        })
    {
        return None;
    }
    if body
        .syntax()
        .descendants()
        .filter_map(ast::LetStmt::cast)
        .filter_map(|statement| statement.pat())
        .filter_map(|pattern| ast::IdentPat::cast(pattern.syntax().clone()))
        .any(|binding| binding.name().is_some_and(|name| name.text() == pattern))
    {
        return None;
    }
    let mut bases = std::collections::BTreeSet::new();
    let mut indirect = false;
    for index in body.syntax().descendants().filter_map(ast::IndexExpr::cast) {
        let Some((base, subscript)) = index_parts(&index) else {
            continue;
        };
        if subscript.syntax().text().to_string() == pattern {
            if let Some(root) = root_base(base) {
                bases.insert(root);
            }
        } else if uses_binding(&subscript, &pattern) {
            indirect = true;
        }
    }
    (!indirect && bases.len() == 1).then_some(Candidate {
        lint: &LINT,
        range: range.syntax().text_range(),
        message: "the loop variable is used to index a collection",
    })
}

fn index_parts(index: &ast::IndexExpr) -> Option<(ast::Expr, ast::Expr)> {
    let mut expressions = index.syntax().children().filter_map(ast::Expr::cast);
    Some((expressions.next()?, expressions.next()?))
}

fn root_base(mut expression: ast::Expr) -> Option<String> {
    loop {
        if let Some(index) = ast::IndexExpr::cast(expression.syntax().clone()) {
            expression = index
                .syntax()
                .children()
                .filter_map(ast::Expr::cast)
                .next()?;
            continue;
        }
        if let Some(field) = ast::FieldExpr::cast(expression.syntax().clone()) {
            expression = field.expr()?;
            continue;
        }
        return Some(expression.syntax().text().to_string());
    }
}

fn uses_binding(expression: &ast::Expr, binding: &str) -> bool {
    ast::PathExpr::cast(expression.syntax().clone())
        .and_then(|path| path.path())
        .is_some_and(|path| path.syntax().text().to_string() == binding)
        || expression
            .syntax()
            .descendants()
            .filter_map(ast::PathExpr::cast)
            .any(|path| {
                path.path()
                    .is_some_and(|path| path.syntax().text().to_string() == binding)
            })
}

#[cfg(test)]
#[path = "tests/needless_range_loop.rs"]
mod tests;

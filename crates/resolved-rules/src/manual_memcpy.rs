use ra_ap_syntax::{AstNode, ast, ast::HasArgList, ast::HasName};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_memcpy",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let loop_expr = ast::ForExpr::cast(node.clone())?;
    let pattern = loop_expr.pat()?.syntax().text().to_string();
    let range = loop_expr
        .syntax()
        .children()
        .filter_map(ast::RangeExpr::cast)
        .next()?;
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
    let range_collection = end.receiver()?.syntax().text().to_string();
    let body = loop_expr
        .syntax()
        .children()
        .filter_map(ast::BlockExpr::cast)
        .next()?;
    if body.syntax().descendants().any(|node| {
        ast::BreakExpr::can_cast(node.kind())
            || ast::ContinueExpr::can_cast(node.kind())
            || ast::ReturnExpr::can_cast(node.kind())
            || ast::IfExpr::can_cast(node.kind())
    }) {
        return None;
    }
    let mut statements = body.statements();
    let statement = ast::ExprStmt::cast(statements.next()?.syntax().clone())?;
    if statements.next().is_some() || body.tail_expr().is_some() {
        return None;
    }
    let assignment = ast::BinExpr::cast(statement.expr()?.syntax().clone())?;
    if assignment.op_token()?.text() != "=" {
        return None;
    }
    let lhs = ast::IndexExpr::cast(assignment.lhs()?.syntax().clone())?;
    let rhs = ast::IndexExpr::cast(assignment.rhs()?.syntax().clone())?;
    let (left_base, left_index) = index_parts(&lhs)?;
    let (right_base, right_index) = index_parts(&rhs)?;
    let copies = left_index == pattern
        && right_index == pattern
        && left_base != right_base
        && (left_base == range_collection || right_base == range_collection);
    let function = loop_expr.syntax().ancestors().find_map(ast::Fn::cast)?;
    let slice_parameter = |name: &str| {
        function.param_list().is_some_and(|parameters| {
            parameters.params().any(|parameter| {
                parameter.pat().is_some_and(|pat| {
                    ast::IdentPat::cast(pat.syntax().clone())
                        .and_then(|binding| binding.name())
                        .is_some_and(|binding| binding.text() == name)
                }) && parameter
                    .ty()
                    .is_some_and(|ty| ty.syntax().text().to_string().contains('['))
            })
        })
    };
    let known_slices = slice_parameter(&left_base) && slice_parameter(&right_base);
    (copies && known_slices).then_some(Candidate {
        lint: &LINT,
        range: loop_expr.syntax().text_range(),
        message: "it looks like you're manually copying between slices",
    })
}

fn index_parts(index: &ast::IndexExpr) -> Option<(String, String)> {
    let mut expressions = index.syntax().children().filter_map(ast::Expr::cast);
    Some((
        expressions.next()?.syntax().text().to_string(),
        expressions.next()?.syntax().text().to_string(),
    ))
}

#[cfg(test)]
#[path = "tests/manual_memcpy.rs"]
mod tests;

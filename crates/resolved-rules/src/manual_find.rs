use ra_ap_syntax::{AstNode, ast, ast::HasArgList, ast::HasName};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_find",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let loop_expr = ast::ForExpr::cast(node.clone())?;
    let owner_body = direct_owner_body(&loop_expr)?;
    let mut following = owner_body.statements().skip_while(|statement| {
        statement.syntax().text_range().start() <= loop_expr.syntax().text_range().start()
    });
    if let Some(statement) = following.next() {
        let ast::Stmt::ExprStmt(statement) = statement else {
            return None;
        };
        let ast::Expr::ReturnExpr(ret) = statement.expr()? else {
            return None;
        };
        if ret.expr()?.syntax().text() != "None"
            || following.next().is_some()
            || owner_body.tail_expr().is_some()
        {
            return None;
        }
    } else if let Some(tail) = owner_body.tail_expr()
        && tail.syntax() != loop_expr.syntax()
        && tail.syntax().text() != "None"
        && !matches!(tail, ast::Expr::ReturnExpr(ret) if ret.expr()?.syntax().text() == "None")
    {
        return None;
    }
    let body = loop_expr
        .syntax()
        .children()
        .filter_map(ast::BlockExpr::cast)
        .next()?;
    let mut statements = body.statements();
    let first = statements.next();
    if statements.next().is_some() || (first.is_some() && body.tail_expr().is_some()) {
        return None;
    }
    let branch_expr = if let Some(statement) = first {
        ast::ExprStmt::cast(statement.syntax().clone())?.expr()?
    } else {
        body.tail_expr()?
    };
    let branch = ast::IfExpr::cast(crate::extraction::ungroup(branch_expr)?.syntax().clone())?;
    if branch.else_branch().is_some() {
        return None;
    }
    if branch.condition()?.syntax().descendants().any(|node| {
        ast::ReturnExpr::can_cast(node.kind())
            || ast::BreakExpr::can_cast(node.kind())
            || ast::ContinueExpr::can_cast(node.kind())
            || ast::TryExpr::can_cast(node.kind())
    }) {
        return None;
    }
    let branch_body = branch.then_branch()?;
    let mut branch_statements = branch_body.statements();
    let branch_statement = ast::ExprStmt::cast(branch_statements.next()?.syntax().clone())?;
    if branch_statement.semicolon_token().is_none()
        || branch_statements.next().is_some()
        || branch_body.tail_expr().is_some()
    {
        return None;
    }
    let return_expr = ast::ReturnExpr::cast(branch_statement.expr()?.syntax().clone())?;
    let some_call = ast::CallExpr::cast(return_expr.expr()?.syntax().clone())?;
    if some_call.expr()?.syntax().text() != "Some" {
        return None;
    }
    let mut arguments = some_call.arg_list()?.args();
    let returned = arguments.next()?.syntax().text().to_string();
    if arguments.next().is_some() {
        return None;
    }
    let pattern_node = loop_expr.pat()?;
    let mut bindings = pattern_node
        .syntax()
        .descendants()
        .filter_map(ast::IdentPat::cast);
    let binding = bindings.next()?;
    if bindings.next().is_some() || binding.mut_token().is_some() || binding.at_token().is_some() {
        return None;
    }
    let returned_name = returned.strip_prefix('&').unwrap_or(&returned);
    (binding.name()?.text() == returned_name).then_some(Candidate {
        lint: &LINT,
        range: loop_expr.syntax().text_range(),
        message: "manual implementation of `Iterator::find`",
    })
}

fn direct_owner_body(loop_expr: &ast::ForExpr) -> Option<ast::BlockExpr> {
    let mut found_body = None;
    for ancestor in loop_expr.syntax().ancestors() {
        if ast::Fn::can_cast(ancestor.kind()) || ast::ClosureExpr::can_cast(ancestor.kind()) {
            return found_body;
        }
        if let Some(block) = ast::BlockExpr::cast(ancestor.clone()) {
            if found_body.is_some() {
                return None;
            }
            found_body = Some(block);
        }
    }
    None
}

#[cfg(test)]
#[path = "tests/manual_find.rs"]
mod tests;

//! Local declaration and adjacent statement evidence shared by swap checks.
use crate::{assignment_binding::simple_binding, tail_position::unparenthesized};
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasAttrs, ast::HasName};

pub(crate) fn next(statement: &ast::Stmt) -> Option<ast::Stmt> {
    ast::Stmt::cast(statement.syntax().next_sibling()?)
}

pub(crate) fn declaration(statement: &ast::Stmt) -> Option<(String, ast::Expr)> {
    let ast::Stmt::LetStmt(local) = statement else {
        return None;
    };
    if local.let_else().is_some() || local.attrs().next().is_some() {
        return None;
    }
    let name = simple_binding(local.pat()?)?.name()?.text().to_string();
    Some((name, unparenthesized(local.initializer()?)?))
}

pub(crate) fn const_context(node: &SyntaxNode) -> bool {
    for ancestor in node.ancestors() {
        if let Some(function) = ast::Fn::cast(ancestor.clone()) {
            return function.const_token().is_some();
        }
        if ast::Const::can_cast(ancestor.kind())
            || ast::Static::can_cast(ancestor.kind())
            || ast::BlockExpr::cast(ancestor).is_some_and(|block| block.const_token().is_some())
        {
            return true;
        }
    }
    false
}

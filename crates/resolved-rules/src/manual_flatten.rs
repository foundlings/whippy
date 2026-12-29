use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::ast::HasLoopBody as _;
use crate::iterator_map_site::Site;
use ra_ap_syntax::{SyntaxNode, ast};
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_flatten",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let loop_expr = ast::ForExpr::cast(node.clone())?;
    let binding = loop_expr.pat()?.syntax().text().to_string();
    let body = loop_expr.loop_body()?;
    let mut statements = body.statements();
    let expression = if let Some(statement) = statements.next() {
        if statements.next().is_some() || body.tail_expr().is_some() {
            return None;
        }
        ast::ExprStmt::cast(statement.syntax().clone())?.expr()?
    } else {
        body.tail_expr()?
    };
    let ast::Expr::IfExpr(conditional) = expression else {
        return None;
    };
    if conditional.else_branch().is_some() {
        return None;
    }
    let condition = conditional.condition()?;
    let ast::Expr::LetExpr(let_expr) = condition else {
        return None;
    };
    let ast::Pat::TupleStructPat(variant) = let_expr.pat()? else {
        return None;
    };
    let name = variant.path()?.segment()?.name_ref()?.text().to_string();
    if !matches!(name.as_str(), "Some" | "Ok") {
        return None;
    }
    let mut fields = variant.fields();
    if !matches!(fields.next()?, ast::Pat::IdentPat(_)) || fields.next().is_some() {
        return None;
    }
    let source = let_expr.expr()?;
    if source.syntax().text().to_string() != binding {
        return None;
    }
    loop_expr.iterable()?;
    Some(Site::new(
        node.text_range(),
        node.text_range(),
        IteratorMap::ManualFlatten,
        &LINT,
        "try `.flatten()` and remove the `if let` statement in the for loop",
    ))
}

#[cfg(test)]
#[path = "tests/manual_flatten.rs"]
mod tests;

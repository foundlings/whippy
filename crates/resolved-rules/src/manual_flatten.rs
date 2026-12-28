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
    let statement = ast::ExprStmt::cast(statements.next()?.syntax().clone())?;
    if statements.next().is_some() || body.tail_expr().is_some() {
        return None;
    }
    let conditional = ast::IfExpr::cast(statement.expr()?.syntax().clone())?;
    if conditional.else_branch().is_some() {
        return None;
    }
    let condition = conditional.condition()?;
    let ast::Expr::LetExpr(let_expr) = condition else { return None; };
    let ast::Pat::TupleStructPat(variant) = let_expr.pat()? else {
        return None;
    };
    let name = variant.path()?.segment()?.name_ref()?.text().to_string();
    if !matches!(name.as_str(), "Some" | "Ok") {
        return None;
    }
    let mut fields = variant.fields();
    if !matches!(fields.next()?, ast::Pat::IdentPat(_))
        || fields.next().is_some()
    {
        return None;
    }
    let source = let_expr.expr()?;
    if source.syntax().text().to_string() != binding {
        return None;
    }
    let iterable = loop_expr.iterable()?;
    Some(Site::new(node.text_range(), node.text_range(),
        IteratorMap::ManualFlatten, &LINT, "try `.flatten()` and remove the `if let` statement in the for loop"))
}

#[cfg(test)]
#[path = "tests/manual_flatten.rs"]
mod tests;

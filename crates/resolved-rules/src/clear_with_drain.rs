use crate::extraction::Site;
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
use whippy_evidence::Want;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::clear_with_drain",
    groups: &["clippy::nursery"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let name = call.name_ref()?;
    if name.text() != "drain" {
        return None;
    }
    let list = call.arg_list()?;
    let mut args = list.args();
    let _first = args.next();
    if args.next().is_some() {
        return None;
    }
    let statement = call.syntax().ancestors().find_map(ast::ExprStmt::cast)?;
    statement.semicolon_token()?;
    let expression = statement.expr()?;
    let expression = crate::extraction::ungroup(expression)?;
    if expression.syntax() != call.syntax() {
        return None;
    }
    Some(Site::new(
        call,
        name.syntax(),
        &LINT,
        Want::ClearWithDrain,
        "drain used to clear this collection",
    ))
}

#[cfg(test)]
#[path = "tests/clear_with_drain.rs"]
mod tests;

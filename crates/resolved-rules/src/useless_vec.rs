pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::useless_vec",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[cfg(test)]
#[path = "tests/useless_vec.rs"]
mod tests;

use crate::vector::{Site, vec_macro};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::Want;

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    vec_macro(node)?;
    let expression = node
        .parent()
        .filter(|parent| ast::MacroExpr::can_cast(parent.kind()))?;
    let mut outer = expression
        .ancestors()
        .skip(1)
        .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
        .last()
        .unwrap_or(expression);
    let range = outer
        .parent()
        .filter(|parent| ast::RefExpr::can_cast(parent.kind()))
        .map_or(node.text_range(), |borrow| {
            let range = borrow.text_range();
            outer = borrow;
            range
        });
    let parent = outer.parent()?;
    if ast::LetStmt::can_cast(parent.kind())
        || ast::ArgList::can_cast(parent.kind())
        || ast::MethodCallExpr::can_cast(parent.kind())
        || ast::IndexExpr::can_cast(parent.kind())
        || ast::ForExpr::can_cast(parent.kind())
        || ast::BlockExpr::can_cast(parent.kind())
        || ast::ReturnExpr::can_cast(parent.kind())
        || ast::StmtList::can_cast(parent.kind())
    {
        let mut site = Site::new(&LINT, range, "useless use of `vec!`");
        if ast::ForExpr::can_cast(parent.kind()) {
            site.minimum = Some((1, 53));
        }
        site.boolean(node.text_range(), Want::ArrayInsteadOfVector);
        return Some(site);
    }
    None
}

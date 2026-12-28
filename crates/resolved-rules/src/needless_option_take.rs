use ra_ap_syntax::ast::HasArgList as _;
use crate::option_transform::{Proof, Site};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::StandardItem;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_option_take",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "take" || call.arg_list()?.args().next().is_some() {
        return None;
    }
    let receiver = call.receiver()?;
    if !matches!(
        receiver,
        ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_)
    ) {
        return None;
    }
    Some(Site::new(
        node,
        &LINT,
        "called `Option::take()` on a temporary value",
        [Proof::standard(&call, StandardItem::OptionTake)],
    ))
}

#[cfg(test)]
#[path = "tests/needless_option_take.rs"]
mod tests;

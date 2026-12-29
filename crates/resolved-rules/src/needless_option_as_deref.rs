use ra_ap_syntax::ast::HasArgList as _;
use crate::option_transform::{Proof, Site};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::StandardItem;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_option_as_deref",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    let item = match call.name_ref()?.text() {
        "as_deref" => StandardItem::OptionAsDeref,
        "as_deref_mut" => StandardItem::OptionAsDerefMut,
        _ => return None,
    };
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let receiver = call.receiver()?;
    if item == StandardItem::OptionAsDerefMut && !matches!(receiver, ast::Expr::CallExpr(_)) {
        return None;
    }
    Some(Site::new(
        node,
        &LINT,
        "derefed type is same as origin",
        [
            Proof::standard(&call, item),
            Proof::same_option_types(&receiver, &call),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/needless_option_as_deref.rs"]
mod tests;

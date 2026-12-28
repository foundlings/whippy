use crate::option_transform::{Container, Proof, Site, one, pair, path};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::StandardItem;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::option_zip_none",
    groups: &["clippy::all", "clippy::suspicious", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let (left, right, method) = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        if call.name_ref()?.text() != "zip" {
            return None;
        }
        (
            call.receiver()?,
            one(&call)?,
            Proof::method(&call, Container::Option),
        )
    } else {
        let call = ast::CallExpr::cast(node.clone())?;
        let function = path(call.expr()?)?;
        if function.path()?.segment()?.name_ref()?.text() != "zip" {
            return None;
        }
        let (left, right) = pair(&call)?;
        (left, right, Proof::method(&call, Container::Option))
    };

    let options: Vec<_> = [left, right]
        .into_iter()
        .filter_map(path)
        .map(|path| Proof::item(&path, StandardItem::OptionNone))
        .collect();
    if options.is_empty() {
        return None;
    }
    Some(
        Site::new(
            node,
            &LINT,
            "zipping an Option with None always returns None",
            [method],
        )
        .with_alternatives(options),
    )
}

#[cfg(test)]
#[path = "tests/option_zip_none.rs"]
mod tests;

use crate::option_transform::{Container, Proof, Site, closure, constructor, one};
use ra_ap_syntax::{AstNode, ast, ast::HasName};
use whippy_evidence::StandardItem;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::some_filter",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "filter" {
        return None;
    }
    let constructor = constructor(call.receiver()?)?;
    let (pattern, body) = closure(one(call)?)?;
    if !matches!(pattern, ast::Pat::WildcardPat(_)) {
        let ast::Pat::IdentPat(binding) = pattern else {
            return None;
        };
        let name = binding.name()?;
        if binding.pat().is_some()
            || !name.text().starts_with('_')
            || body.syntax().descendants().any(|node| {
                ast::MacroCall::can_cast(node.kind())
                    || ast::NameRef::cast(node).is_some_and(|used| used.text() == name.text())
            })
        {
            return None;
        }
    }

    Some(Site::new(
        call.syntax(),
        &LINT,
        "filtering a constructed Some with an independent predicate",
        [
            Proof::method(call, Container::Option),
            Proof::item(&constructor, StandardItem::OptionSome),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/some_filter.rs"]
mod tests;

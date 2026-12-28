use crate::option_transform::{Container, Proof, Site, closure, empty_blocks};
use ra_ap_syntax::{AstNode, ast};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::option_as_ref_deref",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "map" {
        return None;
    }
    let (parameter, body) = closure(crate::option_transform::one(call)?)?;
    let body = empty_blocks(body)?;
    if !body.syntax().text().to_string().contains("&**") {
        return None;
    }
    let ast::Expr::MethodCallExpr(as_ref) = call.receiver()? else {
        return None;
    };
    if as_ref.name_ref()?.text() != "as_ref"
        || parameter.syntax().text().to_string().starts_with('&')
    {
        return None;
    }
    Some(Site::new(
        call.syntax(),
        &LINT,
        "called `as_ref().map(|x| &**x)` on an `Option` value",
        [
            Proof::named_method(call, Container::Option, "map"),
            Proof::named_method(&as_ref, Container::Option, "as_ref"),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/option_as_ref_deref.rs"]
mod tests;

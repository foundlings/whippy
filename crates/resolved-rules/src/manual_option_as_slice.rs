use crate::option_transform::{Container, Proof, Site, path};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_option_as_slice",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "map_or" {
        return None;
    }
    let args = call.arg_list()?;
    let mut args = args.args();
    let empty = args.next()?;
    let conversion = args.next()?;
    let empty_text = empty.syntax().text().to_string().replace(' ', "");
    if args.next().is_some() || !matches!(empty_text.as_str(), "&[]" | "&[][..]") {
        return None;
    }
    let path = path(conversion)?;
    let path_text = path.syntax().text().to_string();
    if !matches!(
        path_text.as_str(),
        "std::slice::from_ref" | "core::slice::from_ref"
    ) {
        return None;
    }
    let ast::Expr::MethodCallExpr(as_ref) = call.receiver()? else {
        return None;
    };
    if as_ref.name_ref()?.text() != "as_ref" {
        return None;
    }
    Some(Site::new(
        call.syntax(),
        &LINT,
        "manual implementation of `Option::as_slice`",
        [
            Proof::named_method(call, Container::Option, "map_or"),
            Proof::named_method(&as_ref, Container::Option, "as_ref"),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/manual_option_as_slice.rs"]
mod tests;

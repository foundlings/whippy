use crate::option_transform::{Container, Proof, Site, closure, forwarded_identity_output};
use ra_ap_syntax::{
    AstNode, ast,
    ast::{HasArgList, HasName},
};
use whippy_evidence::StandardItem;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_option_map_or_else",
    groups: &["clippy::all", "clippy::suspicious", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "map_or_else" {
        return None;
    }
    let args = call.arg_list()?;
    let mut args = args.args();
    let _fallback = args.next()?;
    let mapping = args.next()?;
    if args.next().is_some() {
        return None;
    }
    let identity = match mapping {
        ast::Expr::PathExpr(path) => Proof::item(&path, StandardItem::Identity),
        mapping => {
            let (parameter, body) = closure(mapping)?;
            let output = forwarded_identity_output(parameter, body)?;
            Proof::unchanged(&output)
        },
    };
    Some(Site::new(
        call.syntax(),
        &LINT,
        "unused map closure when calling Option::map_or_else",
        [
            Proof::named_method(call, Container::Option, "map_or_else"),
            identity,
        ],
    ))
}

#[cfg(test)]
#[path = "tests/unnecessary_option_map_or_else.rs"]
mod tests;

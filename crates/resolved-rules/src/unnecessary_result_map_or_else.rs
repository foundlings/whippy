use crate::option_transform::{Container, Proof, Site, closure, empty_blocks, forwards};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_result_map_or_else",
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
    let (parameter, body) = closure(mapping)?;
    let body = empty_blocks(body)?;
    let unchanged = Proof::unchanged(&body);
    forwards(parameter, body)?;
    Some(Site::new(
        call.syntax(),
        &LINT,
        "unused map closure when calling Result::map_or_else",
        [
            Proof::named_method(call, Container::Result, "map_or_else"),
            unchanged,
        ],
    ))
}

#[cfg(test)]
#[path = "tests/unnecessary_result_map_or_else.rs"]
mod tests;

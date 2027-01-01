use crate::extraction::{Site, ungroup};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Want;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::option_env_unwrap",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

pub(crate) const MESSAGE: &str = "this will panic at run-time if the environment variable doesn't exist at compile-time";

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if !matches!(call.name_ref()?.text(), "unwrap" | "expect") {
        return None;
    }
    let ast::Expr::MacroExpr(receiver) = ungroup(call.receiver()?)? else {
        return None;
    };
    let path = receiver.macro_call()?.path()?;
    (path.as_single_name_ref()?.text() == "option_env").then(|| {
        Site::new(
            call,
            call.syntax(),
            &LINT,
            Want::BuiltinOptionEnv,
            MESSAGE,
        )
    })
}

#[cfg(test)]
#[path = "tests/option_env_unwrap.rs"]
mod tests;

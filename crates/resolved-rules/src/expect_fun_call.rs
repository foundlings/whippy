use crate::option_transform::{Container, Proof, Site};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::expect_fun_call",
    groups: &["clippy::all", "clippy::perf", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = call.name_ref()?;
    if method.text() != "expect"
        || crate::evaluation::Evaluation::of(call.syntax())
            == crate::evaluation::Evaluation::Constant
    {
        return None;
    }
    let args = call.arg_list()?;
    let mut args = args.args();
    let message = args.next()?;
    if args.next().is_some() || !matches!(message, ast::Expr::CallExpr(_)) {
        return None;
    }
    Some(
        Site::new(
            call.syntax(),
            &LINT,
            "function call inside of `expect`",
            [Proof::named_method(
                call,
                Container::OptionOrResult,
                "expect",
            )],
        )
        .starting_at(&method),
    )
}

#[cfg(test)]
#[path = "tests/expect_fun_call.rs"]
mod tests;

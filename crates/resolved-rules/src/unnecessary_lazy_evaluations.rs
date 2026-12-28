use crate::option_transform::{Container, Proof, Site, empty_blocks};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_lazy_evaluations",
    groups: &["clippy::all", "clippy::style", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = call.name_ref()?.text();
    let (eager, container, lazy) = match method {
        "unwrap_or_else" => ("unwrap_or", Container::OptionOrResult, "unwrap_or_else"),
        "ok_or_else" => ("ok_or", Container::Option, "ok_or_else"),
        "or_else" => ("or", Container::OptionOrResult, "or_else"),
        _ => return None,
    };
    let args = call.arg_list()?;
    let mut args = args.args();
    let body = args.next()?;
    if args.next().is_some() {
        return None;
    }
    let ast::Expr::ClosureExpr(closure) = crate::extraction::ungroup(body)? else {
        return None;
    };
    let parameters = closure.param_list()?.params().collect::<Vec<_>>();
    if parameters.len() > 1 {
        return None;
    }
    let expression = empty_blocks(closure.body()?)?;
    if parameters.first().is_some_and(|parameter| {
        parameter.pat().is_some_and(|pat| {
            expression
                .syntax()
                .text()
                .to_string()
                .contains(&pat.syntax().text().to_string())
        })
    }) {
        return None;
    }
    if !matches!(expression, ast::Expr::Literal(_)) {
        return None;
    }
    let _paired_eager_method = eager;
    Some(Site::new(
        call.syntax(),
        &LINT,
        "unnecessary lazy evaluation",
        [Proof::named_method(call, container, lazy)],
    ))
}

#[cfg(test)]
#[path = "tests/unnecessary_lazy_evaluations.rs"]
mod tests;

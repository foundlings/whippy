use crate::string_sites::{fact, range, Site};
use ra_ap_syntax::{AstNode, ast::{self, HasArgList}};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint { name: "clippy::manual_pattern_char_comparison", groups: &["clippy::default", "clippy::style"], default: whippy_levels::Level::Warn };

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let receiver = call.receiver()?;
    let arguments = call.arg_list()?;
    let pattern = arguments.args().last()?;
    let ast::Expr::ClosureExpr(closure) = pattern else { return None; };
    let body = closure.body()?;
    let parameter = closure.param_list()?.params().next()?.pat()?.syntax().text().to_string();
    let text = body.syntax().text().to_string().replace(' ', "");
    let left = format!("{parameter}==");
    let right = format!("=={parameter}");
    if !text.split("||").all(|part| {
        part.strip_prefix(left.as_str()).is_some_and(|literal| literal.starts_with('\'') && literal.ends_with('\''))
            || part.strip_prefix(right.as_str()).is_some_and(|literal| literal.starts_with('\'') && literal.ends_with('\''))
    }) { return None; }
    Some(Site::new(&LINT, range(&pattern), "manual char comparison in pattern", [fact(call, StringFact::StringOrStrMethod), fact(&receiver, StringFact::StringLike)]))
}

#[cfg(test)]
#[path = "tests/manual_pattern_char_comparison.rs"]
mod tests;

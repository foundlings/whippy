use ra_ap_syntax::{AstNode, ast, ast::HasArgList, ast::HasName};
use whippy_evidence::{StringFact, Want};

use crate::format_calls::{Check, Format, question};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::recursive_format_impl",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: whippy_levels::Level::Deny,
};

pub(crate) fn checks<'a>(
    call: &ast::MacroCall,
    format: &'a Format<'_>,
) -> impl Iterator<Item = Check> + 'a {
    let display_impl = call
        .syntax()
        .ancestors()
        .find_map(ast::Fn::cast)
        .filter(|function| function.name().is_some_and(|name| name.text() == "fmt"))
        .and_then(|function| function.syntax().ancestors().find_map(ast::Impl::cast))
        .and_then(|implementation| implementation.trait_())
        .is_some_and(|trait_| {
            trait_.syntax().text().to_string().rsplit("::").next() == Some("Display")
        });
    format.plain_arguments().filter_map(move |expression| {
        if !display_impl {
            return None;
        }
        let ast::Expr::MethodCallExpr(method) = expression else {
            return None;
        };
        if method.name_ref()?.text() != "to_string"
            || method.arg_list()?.args().next().is_some()
            || method.receiver()?.syntax().text().to_string() != "self"
        {
            return None;
        }
        Some(Check {
            lint: &LINT,
            message: "using `self.to_string` in a Display implementation will cause infinite recursion",
            range: format.range,
            evidence: Some(question(
                format.source(method.syntax().text_range())?,
                Want::StringFact(StringFact::ToString),
            )),
        })
    })
}

#[cfg(test)]
#[path = "tests/recursive_format_impl.rs"]
mod tests;

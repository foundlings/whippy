use crate::string_sites::{fact, method, Site};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::str_split_at_newline",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "split" {
        return None;
    }
    let arguments = call.arg_list()?;
    let pattern = arguments.args().next()?;
    if arguments.args().count() != 1 || !is_newline_literal(pattern) {
        return None;
    }
    let trim = method(call.receiver()?, &["trim"], 0)?;
    if matches!(
        crate::string_sites::peel(trim.receiver()?)?,
        ast::Expr::Literal(_)
    ) {
        return None;
    }
    let trim_start = trim.name_ref()?.syntax().text_range().start();
    Some(
        Site::new(
            &LINT,
            crate::string_sites::range(call),
            "using `str.trim().split()` with hard-coded newlines",
            [
                fact(call, StringFact::StrMethod),
                fact(&trim, StringFact::StrMethod),
            ],
        )
        .with_maybe_incorrect_edit(
            ra_ap_syntax::TextRange::new(trim_start, call.syntax().text_range().end()),
            "lines()",
        ),
    )
}

fn is_newline_literal(expression: ast::Expr) -> bool {
    let Some(ast::Expr::Literal(literal)) = crate::string_sites::peel(expression) else {
        return false;
    };
    match literal.kind() {
        ast::LiteralKind::Char(character) => matches!(character.value(), Ok('\n')),
        ast::LiteralKind::String(string) => {
            matches!(string.value(), Ok(value) if value == "\n" || value == "\r\n")
        },
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/str_split_at_newline.rs"]
mod tests;

use crate::string_sites::{fact, item, primitive_method, range, Site};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::{StandardItem, StringFact};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::to_digit_is_some",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if crate::evaluation::Evaluation::of(call.syntax()) == crate::evaluation::Evaluation::Constant
        && !crate::written_msrv::supports_at(call.syntax(), (1, 87))
    {
        return None;
    }
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    match call.receiver()? {
        ast::Expr::MethodCallExpr(digit)
            if digit.name_ref()?.text() == "to_digit" && digit.arg_list()?.args().count() == 1 =>
        {
            let receiver = digit.receiver()?;
            return Some(Site::new(
                &LINT,
                range(call),
                "use of `.to_digit(..).is_some()`",
                [
                    fact(&receiver, StringFact::Character),
                    primitive_method(&digit, "to_digit"),
                    item(call, StandardItem::OptionIsSome),
                ],
            ));
        },
        ast::Expr::CallExpr(digit)
            if digit.expr()?.syntax().text() == "char::to_digit"
                && digit.arg_list()?.args().count() == 2 =>
        {
            let receiver = digit.arg_list()?.args().next()?;
            return Some(Site::new(
                &LINT,
                range(call),
                "use of `.to_digit(..).is_some()`",
                [
                    fact(&receiver, StringFact::Character),
                    primitive_method(&digit, "to_digit"),
                    item(call, StandardItem::OptionIsSome),
                ],
            ));
        },
        _ => None,
    }
}

#[cfg(test)]
#[path = "tests/to_digit_is_some.rs"]
mod tests;

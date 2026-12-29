use crate::string_sites::{fact, primitive_method, range, Site};
use ra_ap_syntax::{
    AstToken,
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::is_digit_ascii_radix",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let receiver = call.receiver()?;
    let mut args = call.arg_list()?.args();
    let radix = args.next()?;
    if args.next().is_some() {
        return None;
    }
    let ast::Expr::Literal(literal) = radix else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    if !matches!(number.text(), "10" | "16" | "0x10" | "0X10") {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(call),
        "use of `char::is_digit` with literal ASCII radix",
        [
            fact(&receiver, StringFact::Character),
            primitive_method(call, "is_digit"),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/is_digit_ascii_radix.rs"]
mod tests;

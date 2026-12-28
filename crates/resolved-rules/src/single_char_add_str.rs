use crate::string_sites::{method, peel, range, fact, Site};
use ra_ap_syntax::{
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::single_char_add_str",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let mut args = call.arg_list()?.args();
    let argument = match call.name_ref()?.text() {
        "push_str" => args.next()?,
        "insert_str" => {
            args.next()?;
            args.next()?
        },
        _ => return None,
    };
    if args.next().is_some() {
        return None;
    }
    let mut requirements = vec![fact(call, StringFact::StringMethod)];
    let argument = peel(argument)?;
    if let ast::Expr::Literal(literal) = argument {
        let ast::LiteralKind::String(token) = literal.kind() else {
            return None;
        };
        if !matches!(token.value(), Ok(value) if value.chars().count() == 1) {
            return None;
        }
    } else {
        let ast::Expr::RefExpr(reference) = argument else {
            return None;
        };
        if reference.mut_token().is_some() || reference.raw_token().is_some() {
            return None;
        }
        let conversion = method(reference.expr()?, &["to_string"], 0)?;
        requirements.push(fact(&conversion, StringFact::ToString));
        requirements.push(fact(&conversion.receiver()?, StringFact::Character));
    }
    Some(Site::new(
        &LINT,
        range(call),
        "adding a single-character string to String",
        requirements,
    ))
}

#[cfg(test)]
#[path = "tests/single_char_add_str.rs"]
mod tests;

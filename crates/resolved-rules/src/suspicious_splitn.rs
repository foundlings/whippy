use crate::string_sites::{fact, range, Message, Site};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::suspicious_splitn",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

pub(crate) fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    let name = call.name_ref()?.text().to_string();
    if !matches!(
        name.as_str(),
        "splitn" | "rsplitn" | "splitn_mut" | "rsplitn_mut"
    ) {
        return None;
    }
    let mut args = call.arg_list()?.args();
    let count = args.next()?;
    args.next()?;
    if args.next().is_some() {
        return None;
    }
    let literal_count = match &count {
        ast::Expr::Literal(literal) => match literal.kind() {
            ast::LiteralKind::IntNumber(number) => number.value().ok(),
            _ => None,
        },
        _ => None,
    };
    if literal_count.is_some_and(|value| value > 1) {
        return None;
    }
    let dynamic_count = literal_count.is_none();
    if dynamic_count && !matches!(count, ast::Expr::PathExpr(_) | ast::Expr::BinExpr(_)) {
        return None;
    }
    if matches!(
        call.receiver()?.syntax().text().to_string().as_str(),
        "\"\"" | "[]"
    ) {
        return None;
    }
    let method = name.as_str();
    let (zero_message, one_message) = match method {
        "splitn" => (
            "`splitn` called with `0` splits",
            "`splitn` called with `1` split",
        ),
        "rsplitn" => (
            "`rsplitn` called with `0` splits",
            "`rsplitn` called with `1` split",
        ),
        "splitn_mut" => (
            "`splitn_mut` called with `0` splits",
            "`splitn_mut` called with `1` split",
        ),
        "rsplitn_mut" => (
            "`rsplitn_mut` called with `0` splits",
            "`rsplitn_mut` called with `1` split",
        ),
        _ => return None,
    };
    let message = match literal_count {
        Some(0) => Message::Static(zero_message),
        Some(1) => Message::Static(one_message),
        Some(_) => return None,
        None => Message::IntegerChoice {
            range: count.syntax().text_range(),
            zero: zero_message,
            one: one_message,
        },
    };
    Some(Site::with_message(
        &LINT,
        range(&call),
        message,
        [fact(&call, StringFact::SplitMethod)],
    ))
}

#[cfg(test)]
#[path = "tests/suspicious_splitn.rs"]
mod tests;

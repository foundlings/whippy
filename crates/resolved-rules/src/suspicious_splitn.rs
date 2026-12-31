use crate::string_sites::{fact, range, Site};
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
    if literal_count.is_none()
        && !matches!(count, ast::Expr::PathExpr(_) | ast::Expr::BinExpr(_))
    {
        return None;
    }
    if matches!(
        call.receiver()?.syntax().text().to_string().as_str(),
        "\"\"" | "[]"
    ) {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(&call),
        "split limit makes this iterator unhelpful",
        [
            fact(&call, StringFact::SplitMethod),
            crate::string_sites::Requirement::ConstantAtMostOne(count.syntax().text_range()),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/suspicious_splitn.rs"]
mod tests;

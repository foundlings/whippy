use crate::string_sites::{fact, range, Site};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_splitn",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(node: &SyntaxNode) -> Option<Site> {
    let terminal = ast::MethodCallExpr::cast(node.clone())?;
    let terminal_name = terminal.name_ref()?.text().to_string();
    let terminal_args = terminal.arg_list()?;
    let used = match terminal_name.as_str() {
        "next" if terminal_args.args().next().is_none() => 0_u128,
        "nth" => {
            let text = terminal_args.args().next()?.syntax().text().to_string();
            if terminal_args.args().count() != 1 {
                return None;
            }
            parse_count(&text)?
        },
        _ => return None,
    };
    let split = ast::MethodCallExpr::cast(terminal.receiver()?.syntax().clone())?;
    let split_name = split.name_ref()?.text().to_string();
    if !matches!(split_name.as_str(), "splitn" | "rsplitn") {
        return None;
    }
    let mut split_args = split.arg_list()?.args();
    let count_text = split_args.next()?.syntax().text().to_string();
    split_args.next()?;
    if split_args.next().is_some() {
        return None;
    }
    let count = parse_count(&count_text)?;
    if count <= used.checked_add(1)? {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(&split),
        "split limit exceeds the number of requested items",
        [fact(&split, StringFact::StrMethod)],
    ))
}

fn parse_count(text: &str) -> Option<u128> {
    text.parse().ok()
}

#[cfg(test)]
#[path = "tests/needless_splitn.rs"]
mod tests;

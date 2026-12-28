use crate::string_sites::{fact, range, Site};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList, HasAttrs},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_split_once",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(node: &SyntaxNode) -> Option<Site> {
    let terminal = ast::MethodCallExpr::cast(node.clone())?;
    let terminal_name_token = terminal.name_ref()?;
    let terminal_name = terminal_name_token.text();
    let split = if terminal_name == "nth"
        && terminal.arg_list()?.args().next()?.syntax().text() == "1"
        && terminal.arg_list()?.args().count() == 1
    {
        ast::MethodCallExpr::cast(terminal.receiver()?.syntax().clone())?
    } else if terminal_name == "next" && terminal.arg_list()?.args().next().is_none() {
        let skip = ast::MethodCallExpr::cast(terminal.receiver()?.syntax().clone())?;
        if skip.name_ref()?.text() != "skip"
            || skip.arg_list()?.args().next()?.syntax().text() != "1"
            || skip.arg_list()?.args().count() != 1
        {
            return None;
        }
        ast::MethodCallExpr::cast(skip.receiver()?.syntax().clone())?
    } else {
        return None;
    };
    if !matches!(split.name_ref()?.text(), "splitn" | "rsplitn") {
        return None;
    }
    let mut split_args = split.arg_list()?.args();
    if split_args.next()?.syntax().text() != "2" {
        return None;
    }
    split_args.next()?;
    if split_args.next().is_some() || !supports_split_once(node) {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(&split),
        "manual split_once implementation",
        [fact(&split, StringFact::StrMethod)],
    ))
}

fn supports_split_once(node: &SyntaxNode) -> bool {
    for owner in node.ancestors().filter_map(ast::AnyHasAttrs::cast) {
        let mut versions = owner.attrs().filter_map(|attr| attr.meta()).filter(|meta| {
            meta.path()
                .is_some_and(|path| path.syntax().text().to_string() == "clippy::msrv")
        });
        let Some(first) = versions.next() else {
            continue;
        };
        if versions.next().is_some() {
            return false;
        }
        let ast::Meta::KeyValueMeta(meta) = first else {
            return false;
        };
        let Some(ast::Expr::Literal(literal)) = meta.expr() else {
            return false;
        };
        let ast::LiteralKind::String(text) = literal.kind() else {
            return false;
        };
        let Some(version) = text
            .text()
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
            .and_then(parse_version)
        else {
            return false;
        };
        return version >= (1, 52);
    }
    true
}

fn parse_version(value: &str) -> Option<(u32, u32)> {
    let mut parts = value.split('.');
    let version = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    if let Some(patch) = parts.next() {
        patch.parse::<u32>().ok()?;
    }
    parts.next().is_none().then_some(version)
}

#[cfg(test)]
#[path = "tests/manual_split_once.rs"]
mod tests;

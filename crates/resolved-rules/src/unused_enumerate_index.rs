use crate::iterator_map_site::{Method, Site, bare, closure};
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasName};
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unused_enumerate_index",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let (receiver, pattern) = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        let method = Method::one_of(
            &call,
            &[
                "for_each",
                "all",
                "any",
                "filter_map",
                "find_map",
                "flat_map",
                "map",
            ],
        )?;
        let closure = closure(method.argument()?)?;
        let params = closure.param_list()?;
        (call.receiver()?, params.params().next()?.pat()?)
    } else {
        let loop_ = ast::ForExpr::cast(node.clone())?;
        (loop_.iterable()?, loop_.pat()?)
    };
    let ast::Pat::TuplePat(tuple) = pattern else {
        return None;
    };
    let mut fields = tuple.fields();
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only wildcards and unused underscore bindings can discard the index"
    )]
    let discards_index = match fields.next()? {
        ast::Pat::WildcardPat(_) => true,
        ast::Pat::IdentPat(binding) => {
            binding.pat().is_none() && binding.name()?.text().starts_with('_')
        },
        _ => false,
    };
    if !discards_index || fields.next().is_none() || fields.next().is_some() {
        return None;
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only a direct call or a path to a local initializer can prove the adapter"
    )]
    let range = match bare(receiver)? {
        ast::Expr::MethodCallExpr(call) => {
            Method::named(&call, "enumerate")?;
            TextRange::new(
                call.dot_token()?.text_range().start(),
                call.syntax().text_range().end(),
            )
        },
        ast::Expr::PathExpr(path) => path.syntax().text_range(),
        _ => return None,
    };
    Some(Site::new(
        node.text_range(),
        range,
        IteratorMap::UnusedEnumerateIndex,
        &LINT,
        "you seem to use .enumerate() and immediately discard the index",
    ))
}

#[cfg(test)]
#[path = "tests/unused_enumerate_index.rs"]
mod tests;

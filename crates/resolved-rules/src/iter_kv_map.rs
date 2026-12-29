use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, ast, ast::HasName};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_kv_map",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::one_of(call, &["map", "flat_map", "filter_map"])?;
    let ast::Expr::MethodCallExpr(iter) = crate::iterator_map_site::bare(call.receiver()?)? else {
        return None;
    };
    if !matches!(iter.name_ref()?.text(), "iter" | "into_iter") {
        return None;
    }
    let ast::Expr::ClosureExpr(closure) = method.argument()? else {
        return None;
    };
    let mut parameters = closure.param_list()?.params();
    let parameter = parameters.next()?.pat()?;
    if parameters.next().is_some() {
        return None;
    }
    let ast::Pat::TuplePat(tuple) = parameter else {
        return None;
    };
    let mut fields = tuple.syntax().children().filter_map(ast::Pat::cast);
    let first = fields.next()?;
    let second = fields.next()?;
    if fields.next().is_some() {
        return None;
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only wildcard spellings used by this projection are relevant"
    )]
    let is_wild = |pattern: &ast::Pat| match pattern {
        ast::Pat::WildcardPat(_) => true,
        ast::Pat::IdentPat(binding) => binding
            .name()
            .is_some_and(|name| name.text().starts_with('_')),
        _ => false,
    };
    let is_binding = |pattern: &ast::Pat| matches!(pattern, ast::Pat::IdentPat(binding) if binding.name().is_some());
    if !((is_wild(&first) && is_binding(&second) && !is_wild(&second))
        || (is_wild(&second) && is_binding(&first) && !is_wild(&first)))
    {
        return None;
    }
    Some(Site::new(
        method.expression(),
        call.syntax().text_range(),
        IteratorMap::KeyValueMap,
        &LINT,
        "iterating on a map's values",
    ))
}

#[cfg(test)]
#[path = "tests/iter_kv_map.rs"]
mod tests;

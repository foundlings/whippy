use crate::iterator_map_site::{Method, Site, identity_input_with_struct_reconstruction};
use ra_ap_syntax::{TextSize, ast};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::map_identity",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::one_of(call, &["map", "map_err"])?;
    let argument = crate::iterator_map_site::bare(method.argument()?)?;
    if let ast::Expr::ClosureExpr(closure) = &argument
        && let Some(ty) = closure.param_list()?.params().next()?.ty()
        && !matches!(ty, ast::Type::InferType(_))
    {
        return None;
    }
    identity_input_with_struct_reconstruction(argument)?;
    Some(Site::new(
        method.expression(),
        ra_ap_syntax::TextRange::new(
            method.range().start().checked_sub(TextSize::from(1))?,
            method.range().end(),
        ),
        IteratorMap::MapIdentity,
        &LINT,
        "unnecessary map of the identity function",
    ))
}

#[cfg(test)]
#[path = "tests/map_identity.rs"]
mod tests;

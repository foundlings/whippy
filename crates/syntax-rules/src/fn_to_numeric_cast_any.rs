use ra_ap_syntax::SyntaxNode;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::fn_to_numeric_cast_any",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[cfg(test)]
#[must_use]
pub(crate) fn check(node: &SyntaxNode) -> Option<crate::function_cast::Site> {
    let site = crate::function_cast::Site::lower(node)?;
    site.lints().any(|lint| lint.name == LINT.name).then_some(site)
}

#[cfg(test)]
#[path = "tests/fn_to_numeric_cast_any.rs"]
mod tests;

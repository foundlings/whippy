#[cfg(test)]
use ra_ap_syntax::SyntaxNode;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::fn_to_numeric_cast_with_truncation",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[cfg(test)]
#[must_use]
pub(crate) fn check(node: &SyntaxNode) -> Option<crate::function_cast::Site> {
    let site = crate::function_cast::Site::lower(node)?;
    (site.lint().name == LINT.name).then_some(site)
}

#[path = "tests/fn_to_numeric_cast_with_truncation.rs"]
#[cfg(test)]
mod tests;

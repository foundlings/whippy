use ra_ap_syntax::SyntaxNode;
use crate::string_sites::Site;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::chars_next_cmp",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(node: &SyntaxNode) -> Option<Site> {
    crate::chars_cmp::lower(node, &LINT, "next")
}

#[cfg(test)]
#[path = "tests/chars_next_cmp.rs"]
mod tests;

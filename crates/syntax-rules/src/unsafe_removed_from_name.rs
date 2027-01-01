use ra_ap_syntax::ast::HasName as _;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unsafe_removed_from_name",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Vec<(Candidate, String)> {
    if !ast::Use::can_cast(node.kind()) {
        return Vec::new();
    }
    let Some(range) = crate::item_span(node) else {
        return Vec::new();
    };
    node.descendants()
        .filter_map(ast::UseTree::cast)
        .filter_map(|tree| {
            let alias = tree.rename()?.name()?.ident_token()?;
            if alias.text() == "_" {
                return None;
            }
            let source_name = tree.path()?.segment()?.name_ref()?.ident_token()?;
            let source_name = crate::identifier(&source_name);
            let alias_name = crate::identifier(&alias);
            ((source_name.contains("Unsafe") || source_name.contains("unsafe"))
                && !alias_name.contains("Unsafe")
                && !alias_name.contains("unsafe"))
            .then(|| {
                (
                    Candidate {
                        lint: &LINT,
                        range,
                        message: "unsafe removed from imported item name",
                    },
                    format!(
                        "removed `unsafe` from the name of `{source_name}` in use as `{alias_name}`"
                    ),
                )
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/unsafe_removed_from_name.rs"]
mod tests;

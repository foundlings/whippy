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
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let import = ast::Use::cast(node.clone())?;
    let tree = import.use_tree()?;
    if tree.use_tree_list().is_some() {
        return None;
    }
    let rename = tree.rename()?;
    let alias = rename.name()?.ident_token()?;
    if alias.text() == "_" {
        return None;
    }
    let source_name = tree.path()?.segment()?.name_ref()?.ident_token()?;
    let source_name = crate::identifier(&source_name);
    let alias_name = crate::identifier(&alias);
    if (source_name.contains("Unsafe") || source_name.contains("unsafe"))
        && !alias_name.contains("Unsafe")
        && !alias_name.contains("unsafe")
    {
        return Some(Candidate {
            lint: &LINT,
            range: crate::item_span(node)?,
            message: "unsafe removed from imported item name",
        });
    }
    None
}

#[cfg(test)]
#[path = "tests/unsafe_removed_from_name.rs"]
mod tests;

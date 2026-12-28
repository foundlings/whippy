use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_self_imports",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    if !ast::Use::can_cast(node.kind()) {
        return;
    }
    for tree in node.descendants().filter_map(ast::UseTree::cast) {
        if let Some(candidate) = single_self(node, &tree) {
            candidates.push(candidate);
        }
    }
}

fn single_self(import: &SyntaxNode, tree: &ast::UseTree) -> Option<Candidate> {
    tree.path()?;
    let mut members = tree.use_tree_list()?.use_trees();
    let member = members.next()?;
    if members.next().is_some() || member.use_tree_list().is_some() || member.star_token().is_some()
    {
        return None;
    }
    let path = member.path()?;
    if !crate::spelling(path.syntax(), &["self"]) {
        return None;
    }
    let range = if tree.syntax().parent().as_ref() == Some(import) {
        crate::item_span(import)?
    } else {
        tree.syntax().text_range()
    };
    Some(Candidate {
        lint: &LINT,
        range,
        message: "import ending with `::{self}`",
    })
}

#[cfg(test)]
#[path = "tests/unnecessary_self_imports.rs"]
mod tests;

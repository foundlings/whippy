//! Hash implementations paired with both standard borrowed string views.
use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{HasName, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::impl_hash_borrow_with_str_and_bytes",
    groups: &["clippy::correctness", "clippy::all"],
    default: Level::Deny,
};

fn imports_hash(scope: &SyntaxNode) -> bool {
    scope.children().filter_map(ast::Use::cast).any(|item| {
        let Some(tree) = item.use_tree() else {
            return false;
        };
        if item
            .attrs()
            .any(|attr| matches!(attr.simple_name().as_deref(), Some("cfg" | "cfg_attr")))
        {
            return false;
        }
        ["std", "core"].into_iter().any(|library| {
            let direct = crate::spelling(tree.syntax(), &[library, "::", "hash", "::", "Hash"]);
            let grouped = tree
                .path()
                .is_some_and(|path| crate::spelling(path.syntax(), &[library, "::", "hash"]))
                && tree.use_tree_list().is_some_and(|group| {
                    group
                        .use_trees()
                        .any(|leaf| crate::spelling(leaf.syntax(), &["Hash"]))
                });
            (direct || grouped)
                && !scope
                    .children()
                    .filter_map(ast::Module::cast)
                    .any(|module| module.name().is_some_and(|name| name.text() == library))
        })
    })
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let implementation = ast::Impl::cast(node.clone())?;
    let trait_type = implementation.trait_()?;
    let scope = node.parent()?;
    if !["std", "core"]
        .into_iter()
        .any(|library| crate::spelling(trait_type.syntax(), &[library, "::", "hash", "::", "Hash"]))
        && !(crate::spelling(trait_type.syntax(), &["Hash"]) && imports_hash(&scope))
    {
        return None;
    }
    let self_type = implementation.self_ty()?.syntax().text().to_string();
    let mut borrow_str = false;
    let mut borrow_bytes = false;
    for other in scope.children().filter_map(ast::Impl::cast) {
        if other
            .self_ty()
            .is_none_or(|ty| ty.syntax().text().to_string() != self_type)
        {
            continue;
        }
        let Some(trait_type) = other.trait_() else {
            continue;
        };
        let written = trait_type.syntax().text().to_string();
        let written = written.replace(' ', "");
        let Some(argument) = written
            .strip_prefix("std::borrow::Borrow<")
            .or_else(|| written.strip_prefix("core::borrow::Borrow<"))
            .and_then(|argument| argument.strip_suffix('>'))
        else {
            continue;
        };
        borrow_str |= argument == "str";
        borrow_bytes |= argument == "[u8]";
    }
    (borrow_str && borrow_bytes).then_some(Candidate {
        lint: &LINT,
        range: trait_type.syntax().text_range(),
        message: "the semantics of `Borrow<T>` around `Hash` can't be satisfied when both `Borrow<str>` and `Borrow<[u8]>` are implemented",
    })
}

#[cfg(test)]
#[path = "tests/impl_hash_borrow_with_str_and_bytes.rs"]
mod tests;

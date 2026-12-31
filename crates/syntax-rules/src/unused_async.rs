//! Private written async functions that contain no await in their own future.
use std::collections::BTreeSet;
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unused_async",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

fn direct_call(path: &ast::PathExpr) -> bool {
    path.syntax().parent().is_some_and(|parent| {
        ast::CallExpr::cast(parent.clone())
            .and_then(|call| call.expr())
            .is_some_and(|callee| callee.syntax() == path.syntax())
    })
}

fn path_name(path: &ast::PathExpr) -> Option<String> {
    path.path()?
        .segment()?
        .name_ref()
        .map(|name| {
            name.text()
                .strip_prefix("r#")
                .unwrap_or(name.text())
                .to_owned()
        })
}

fn function_name(function: &ast::Fn) -> Option<String> {
    let name = function.name()?;
    Some(
        name.text()
            .strip_prefix("r#")
            .unwrap_or(name.text())
            .to_owned(),
    )
}

fn async_boundary(node: &SyntaxNode, function: &ast::Fn) -> bool {
    for ancestor in node.ancestors().skip(1) {
        if ancestor == function.syntax().clone() {
            return false;
        }
        if ast::Fn::can_cast(ancestor.kind()) {
            return true;
        }
        if let Some(block) = ast::BlockExpr::cast(ancestor.clone())
            && block.async_token().is_some()
        {
            return true;
        }
        if let Some(closure) = ast::ClosureExpr::cast(ancestor)
            && closure.async_token().is_some()
        {
            return true;
        }
    }
    true
}

fn has_own_await(function: &ast::Fn) -> bool {
    function.body().is_some_and(|body| {
        body.syntax()
            .descendants()
            .filter(|node| ast::AwaitExpr::can_cast(node.kind()))
            .any(|node| !async_boundary(&node, function))
    })
}

fn has_stub(function: &ast::Fn) -> bool {
    function.body().is_some_and(|body| {
        body.syntax()
            .descendants()
            .filter_map(ast::MacroExpr::cast)
            .any(|expression| {
                let text = expression.syntax().text().to_string();
                let text = text.trim_start();
                text.starts_with("todo!") || text.starts_with("unimplemented!")
            })
    })
}

fn has_explicit_visibility(function: &ast::Fn) -> bool {
    function.visibility().is_some()
}

/// Collect functions once per file and use one file-level pass for function-value paths.
#[must_use]
pub fn collect(root: &SyntaxNode) -> Vec<Candidate> {
    let value_paths: BTreeSet<String> = root
        .descendants()
        .filter_map(ast::PathExpr::cast)
        .filter(|path| !direct_call(path))
        .filter_map(|path| path_name(&path))
        .collect();

    root.descendants()
        .filter_map(ast::Fn::cast)
        .filter_map(|function| {
            let async_token = function.async_token()?;
            let name = function_name(&function)?;
            let parent = function.syntax().parent()?;
            let is_free = ast::SourceFile::can_cast(parent.kind())
                || ast::ItemList::can_cast(parent.kind());
            let is_inherent = parent
                .parent()
                .and_then(ast::Impl::cast)
                .is_some_and(|implementation| implementation.trait_().is_none());
            if !(is_free || is_inherent)
                || has_explicit_visibility(&function)
                || has_own_await(&function)
                || has_stub(&function)
                || value_paths.contains(&name)
            {
                return None;
            }
            let body = function.body()?;
            Some(Candidate {
                lint: &LINT,
                range: TextRange::new(
                    async_token.text_range().start(),
                    body.syntax().text_range().end(),
                ),
                message: "unused `async` for function with no await statements",
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/unused_async.rs"]
mod tests;

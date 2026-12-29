//! Inherent iterator-like methods with a directly written standard signature.
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasName},
};
use crate::method_signature::{Receiver, exportable, only_receiver};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::should_implement_trait",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let method = ast::Fn::cast(node.clone())?;
    if method.name()?.text() != "next" {
        return None;
    }
    if !exportable(&method) || only_receiver(&method)? != Receiver::Mutable {
        return None;
    }
    let implementation = node.ancestors().find_map(ast::Impl::cast)?;
    if implementation.trait_().is_some() {
        return None;
    }
    let output = method.ret_type()?.ty()?.syntax().text().to_string();
    if !output.starts_with("Option<")
        && !output.starts_with("std::option::Option<")
        && !output.starts_with("core::option::Option<")
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: "method `next` can be confused for `Iterator::next`",
    })
}

#[cfg(test)]
#[path = "tests/should_implement_trait.rs"]
mod tests;

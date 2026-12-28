use crate::extraction::ungroup;
use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::into_iter_on_ref",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "into_iter" {
        return None;
    }
    let receiver = ungroup(call.receiver()?)?;
    let ast::Expr::PrefixExpr(prefix) = receiver else {
        return None;
    };
    (prefix.op_token()?.text() == "&").then_some(Candidate {
        lint: &LINT,
        range: call.name_ref()?.syntax().text_range(),
        message: "`into_iter` called on a reference",
    })
}

#[cfg(test)]
#[path = "tests/into_iter_on_ref.rs"]
mod tests;

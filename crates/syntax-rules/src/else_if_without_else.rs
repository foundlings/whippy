//! Only the final written else-if in each chain can lack an else.
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::else_if_without_else",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(branch: &ast::IfExpr) -> Option<Candidate> {
    if branch.else_token().is_some() || branch.then_branch().is_none() {
        return None;
    }
    let parent = ast::IfExpr::cast(branch.syntax().parent()?)?;
    let ast::ElseBranch::IfExpr(alternative) = parent.else_branch()? else {
        return None;
    };
    if alternative != *branch {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(
            branch.if_token()?.text_range().start(),
            branch.syntax().text_range().end(),
        ),
        message: "`if` expression with an `else if`, but without a final `else`",
    })
}

#[cfg(test)]
#[path = "tests/else_if_without_else.rs"]
mod tests;

use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::FutureCheck;
use whippy_levels::{Level, Lint};

use crate::future_site::Site;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::let_underscore_future",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(statement: &ast::LetStmt) -> Option<Site> {
    if statement.ty().is_some() || !matches!(statement.pat(), Some(ast::Pat::WildcardPat(_))) {
        return None;
    }
    let initializer = statement.initializer()?;

    Some(Site {
        queried: initializer.syntax().text_range(),
        range: statement.syntax().text_range(),
        lint: &LINT,
        proof: FutureCheck::Expression,
        message: "non-binding `let` on a future",
    })
}

#[cfg(test)]
#[path = "tests/let_underscore_future.rs"]
mod tests;

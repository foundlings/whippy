use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::let_with_type_underscore",
    groups: &["clippy::complexity", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(statement: &ast::LetStmt) -> Option<Candidate> {
    let ast::Type::InferType(_) = statement.ty()? else {
        return None;
    };
    let range = TextRange::new(
        statement.let_token()?.text_range().start(),
        statement.syntax().text_range().end(),
    );
    Some(Candidate {
        lint: &LINT,
        range,
        message: "variable declared with type underscore",
    })
}

#[cfg(test)]
#[path = "tests/let_with_type_underscore.rs"]
mod tests;

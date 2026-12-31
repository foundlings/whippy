use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::as_underscore",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let target = cast.ty()?;
    ast::InferType::can_cast(target.syntax().kind()).then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "using `as _` conversion",
    })
}

#[cfg(test)]
#[path = "tests/as_underscore.rs"]
mod tests;

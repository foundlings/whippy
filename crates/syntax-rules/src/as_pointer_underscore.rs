use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::as_pointer_underscore",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let ast::Type::PtrType(pointer) = cast.ty()? else {
        return None;
    };
    let pointee = pointer.ty()?;
    ast::InferType::can_cast(pointee.syntax().kind()).then_some(Candidate {
        lint: &LINT,
        range: pointer.syntax().text_range(),
        message: "using inferred pointer cast",
    })
}

#[cfg(test)]
#[path = "tests/as_pointer_underscore.rs"]
mod tests;

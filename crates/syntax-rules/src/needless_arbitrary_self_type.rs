use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_arbitrary_self_type",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let receiver = crate::syntax_cast::<ast::SelfParam>(node)?;
    let ty = receiver.ty()?;
    let is_self = |target: &ast::Type| crate::spelling(target.syntax(), &["Self"]);
    let start = if let ast::Type::RefType(reference) = &ty {
        if receiver.mut_token().is_some() || !is_self(&reference.ty()?) {
            return None;
        }
        receiver.name()?.syntax().text_range().start()
    } else if is_self(&ty) {
        receiver
            .mut_token()
            .map_or(receiver.name()?.syntax().text_range().start(), |keyword| {
                keyword.text_range().start()
            })
    } else {
        return None;
    };
    Some(Candidate {
        lint: &LINT,
        range: ra_ap_syntax::TextRange::new(start, ty.syntax().text_range().end()),
        message: "the type of the `self` parameter does not need to be arbitrary",
    })
}

#[cfg(test)]
#[path = "tests/needless_arbitrary_self_type.rs"]
mod tests;

use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::inline_fn_without_body",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

#[must_use]
pub fn check(attr: &ast::Attr) -> Option<Candidate> {
    if attr.simple_name()?.as_str() != "inline" {
        return None;
    }
    let function = ast::Fn::cast(attr.syntax().parent()?)?;
    let list = ast::AssocItemList::cast(function.syntax().parent()?)?;
    if function.body().is_some() || !ast::Trait::can_cast(list.syntax().parent()?.kind()) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: attr.syntax().text_range(),
        message: "use of `#[inline]` on a trait method with no body",
    })
}

#[cfg(test)]
#[path = "tests/inline_fn_without_body.rs"]
mod tests;

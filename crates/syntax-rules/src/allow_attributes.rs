use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::allow_attributes",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(attr: &ast::Attr) -> Option<Candidate> {
    let (name, _) = attr.as_simple_call()?;
    if name != "allow" || attr.excl_token().is_some() || !crate::msrv::supports_expect(attr) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: attr.path()?.syntax().text_range(),
        message: "#[allow] attribute found",
    })
}

#[cfg(test)]
#[path = "tests/allow_attributes.rs"]
mod tests;

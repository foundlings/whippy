use ra_ap_syntax::{AstNode, AstToken, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::allow_attributes_without_reason",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(attr: &ast::Attr) -> Option<Candidate> {
    let (name, tree) = attr.as_simple_call()?;
    let message = match name.as_str() {
        "allow" => "`allow` attribute without specifying a reason",
        "expect" => "`expect` attribute without specifying a reason",
        _ => return None,
    };
    if !crate::msrv::supports_expect(attr)
        || crate::attribute_arguments::split(&tree)
            .last()
            .is_some_and(|arg| {
                matches!(arg.as_slice(), [key, eq, value]
                if key.as_token().is_some_and(|token| token.text() == "reason")
                && eq.as_token().is_some_and(|token| token.text() == "=")
                && value.as_token().is_some_and(|token| ast::String::can_cast(token.kind())))
            })
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: attr.syntax().text_range(),
        message,
    })
}

#[cfg(test)]
#[path = "tests/allow_attributes_without_reason.rs"]
mod tests;

use ra_ap_syntax::{
    AstNode,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::just_underscores_and_digits",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(pattern: &ast::IdentPat) -> Option<Candidate> {
    let name = pattern.name()?;
    let text = name.text();
    let identifier = text.strip_prefix("r#").unwrap_or(text);
    if identifier.is_empty()
        || !identifier
            .bytes()
            .all(|byte| byte == b'_' || byte.is_ascii_digit())
    {
        return None;
    }
    let mut parents = pattern.syntax().ancestors().skip(1);
    let owner = parents
        .find(|node| ast::Item::can_cast(node.kind()) || ast::ParamList::can_cast(node.kind()))?;
    let function = if ast::ParamList::can_cast(owner.kind()) {
        owner.parent().and_then(ast::Fn::cast)?
    } else {
        ast::Fn::cast(owner)?
    };
    crate::function_body(&function)?;
    Some(Candidate {
        lint: &LINT,
        range: name.syntax().text_range(),
        message: "consider choosing a more descriptive name",
    })
}

#[cfg(test)]
#[path = "tests/just_underscores_and_digits.rs"]
mod tests;

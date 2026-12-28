//! A record pattern can omit a field's repeated binding name.
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "non_shorthand_field_patterns",
    groups: &[],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let field = ast::RecordPatField::cast(node.clone())?;
    if field.colon_token().is_none() || field.attrs().next().is_some() {
        return None;
    }
    let name = field.name_ref()?;
    let ast::Pat::IdentPat(binding) = field.pat()? else {
        return None;
    };
    if binding.at_token().is_some() {
        return None;
    }
    let binding_name = binding.name()?;
    if name.text().trim_start_matches("r#") != binding_name.text().trim_start_matches("r#") {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: field.syntax().text_range(),
        message: "use shorthand field pattern",
    })
}

#[cfg(test)]
#[path = "tests/non_shorthand_field_patterns.rs"]
mod tests;

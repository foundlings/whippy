use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::single_char_lifetime_names",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    let Some(parameter) = crate::syntax_cast::<ast::LifetimeParam>(node) else {
        return;
    };
    if parameter
        .syntax()
        .ancestors()
        .skip(1)
        .any(|ancestor| ast::TokenTree::can_cast(ancestor.kind()))
    {
        return;
    }
    let Some(lifetime) = parameter.lifetime() else {
        return;
    };
    let Some(name) = lifetime.lifetime_ident_token() else {
        return;
    };
    let identifier = crate::identifier(&name);
    if identifier != "_" && name.text().len() <= 2 {
        candidates.push(Candidate {
            lint: &LINT,
            range: name.text_range(),
            message: "single-character lifetime names are likely uninformative",
        });
    }
}

#[cfg(test)]
#[path = "tests/single_char_lifetime_names.rs"]
mod tests;

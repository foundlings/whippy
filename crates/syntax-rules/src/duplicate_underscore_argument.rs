use ra_ap_syntax::{
    AstNode, SyntaxToken, TextRange,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::duplicate_underscore_argument",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

pub fn check(parameters: &ast::ParamList, candidates: &mut Vec<Candidate>) {
    if !parameters.syntax().parent().is_some_and(|owner| {
        ast::Fn::can_cast(owner.kind()) || ast::ClosureExpr::can_cast(owner.kind())
    }) {
        return;
    }
    let mut originals: Vec<(SyntaxToken, TextRange)> = Vec::new();
    let bindings = parameters.params().filter_map(|parameter| {
        if crate::conditional(parameter.syntax()) {
            return None;
        }
        let ast::Pat::IdentPat(binding) = parameter.pat()? else {
            return None;
        };
        binding.pat().is_none().then_some(binding)
    });
    for binding in bindings {
        let Some(name) = binding.name().and_then(|name| name.ident_token()) else {
            continue;
        };
        let text = identifier(name.text());
        if let Some(plain) = text.strip_prefix('_') {
            if let Some((_, range)) = originals
                .iter()
                .find(|(previous, _)| identifier(previous.text()) == plain)
            {
                candidates.push(Candidate {
                    lint: &LINT,
                    range: *range,
                    message: "argument names differ only by a leading underscore",
                });
            }
        } else {
            originals.push((name, binding.syntax().text_range()));
        }
    }
}

fn identifier(text: &str) -> &str {
    text.strip_prefix("r#").unwrap_or(text)
}

#[cfg(test)]
#[path = "tests/duplicate_underscore_argument.rs"]
mod tests;

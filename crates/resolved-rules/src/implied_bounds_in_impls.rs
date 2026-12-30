use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::implied_bounds_in_impls",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    bounds: Vec<(TextRange, String)>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let written = ast::ImplTraitType::cast(node.clone())?;
        let bounds: Vec<_> = written
            .type_bound_list()?
            .bounds()
            .filter(|bound| matches!(bound.ty(), Some(ast::Type::PathType(_))))
            .map(|bound| {
                (
                    bound.syntax().text_range(),
                    bound.syntax().text().to_string(),
                )
            })
            .collect();
        (bounds.len() >= 2).then(|| Self {
            range: node.text_range(),
            bounds,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.bounds
            .iter()
            .map(|(range, _)| crate::ask(*range, Want::ImpliedBy))
    }

    pub fn check<'a>(&'a self, facts: &'a Facts) -> impl Iterator<Item = (Candidate, String)> + 'a {
        self.bounds.iter().filter_map(|(range, _)| {
            let Some(Answer::Spans(spans)) = facts.answer(crate::span(*range), Want::ImpliedBy)
            else {
                return None;
            };
            let [source] = spans.as_slice() else {
                return None;
            };
            let (_, name) = self
                .bounds
                .iter()
                .find(|(other, _)| other != range && crate::span(*other) == *source)?;
            Some((
                Candidate {
                    lint: &LINT,
                    range: *range,
                    message: "this bound is already implied by another trait bound",
                },
                format!("this bound is already specified as the supertrait of `{name}`"),
            ))
        })
    }
}

#[cfg(test)]
#[path = "tests/implied_bounds_in_impls.rs"]
mod tests;

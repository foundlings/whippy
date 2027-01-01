//! Suggest slice patterns for immutable, read-only index uses in `if let`.
use crate::{SourceEdit, ask};
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::index_refutable_slice",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    question: whippy_evidence::Ask,
    pattern_ranges: Vec<TextRange>,
    name: String,
}

impl Site {
    /// One site per distinct binding name in a written `if let` condition.
    #[must_use]
    pub fn lower(branch: &ast::IfExpr) -> Vec<Self> {
        let Some(ast::Expr::LetExpr(condition)) = branch.condition() else {
            return Vec::new();
        };
        let Some(pattern) = condition.pat() else {
            return Vec::new();
        };
        let mut sites = Vec::new();
        for binding in pattern
            .syntax()
            .descendants()
            .filter_map(ast::IdentPat::cast)
        {
            let Some(name) = binding.name() else {
                continue;
            };
            if binding.mut_token().is_some() || binding.at_token().is_some() {
                continue;
            }
            let name = name.text().to_string();
            if sites.iter().any(|site: &Self| site.name == name) {
                continue;
            }
            let pattern_ranges = pattern
                .syntax()
                .descendants()
                .filter_map(ast::IdentPat::cast)
                .filter(|other| {
                    other
                        .name()
                        .is_some_and(|other_name| other_name.text() == name)
                        && other.mut_token().is_none()
                        && other.at_token().is_none()
                })
                .map(|other| other.syntax().text_range())
                .collect::<Vec<_>>();
            let primary = name_range(&binding);
            sites.push(Self {
                range: primary,
                question: ask(binding.syntax().text_range(), Want::IndexRefutableSlice),
                pattern_ranges,
                name,
            });
        }
        sites
    }

    #[must_use]
    pub fn question(&self) -> whippy_evidence::Ask {
        self.question
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        max_suggested_slice: u64,
    ) -> Option<(Candidate, Vec<SourceEdit>)> {
        let Answer::IndexRefutableSlice(Some(evidence)) =
            facts.answer(self.question.span, Want::IndexRefutableSlice)?
        else {
            return None;
        };
        let max_index = evidence.uses.iter().map(|use_| use_.index).max()?;
        // A project may set an arbitrarily large limit. Bound generated edits
        // even when the source contains a huge literal index.
        if max_index >= max_suggested_slice.min(4096) {
            return None;
        }
        let used = evidence
            .uses
            .iter()
            .map(|use_| use_.index)
            .collect::<std::collections::BTreeSet<_>>();
        let pattern = (0..=max_index)
            .map(|index| {
                if used.contains(&index) {
                    let reference = if evidence.needs_ref { "ref " } else { "" };
                    format!("{reference}{}_{}", self.name, index)
                } else {
                    "_".to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        let mut edits = self
            .pattern_ranges
            .iter()
            .map(|range| SourceEdit {
                range: *range,
                replacement: format!("[{pattern}, ..]"),
            })
            .collect::<Vec<_>>();
        edits.extend(evidence.uses.iter().map(|use_| SourceEdit {
            range: TextRange::new(use_.range.start.into(), use_.range.end.into()),
            replacement: format!("{}_{}", self.name, use_.index),
        }));
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "this binding can be a slice pattern to avoid indexing",
            },
            edits,
        ))
    }
}

fn name_range(binding: &ast::IdentPat) -> TextRange {
    binding
        .name()
        .map_or(binding.syntax().text_range(), |name| {
            name.syntax().text_range()
        })
}

#[cfg(test)]
#[path = "tests/index_refutable_slice.rs"]
mod tests;

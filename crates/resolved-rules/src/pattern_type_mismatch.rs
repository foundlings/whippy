use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, PatternReference, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::pattern_type_mismatch",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone)]
struct Pattern {
    range: TextRange,
    shared: Ask,
    mutable: Ask,
}

#[derive(Clone)]
pub struct Site {
    range: TextRange,
    patterns: Vec<Pattern>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if node.ancestors().any(|ancestor| {
            matches!(
                ancestor.kind(),
                SyntaxKind::MACRO_CALL | SyntaxKind::MACRO_DEF | SyntaxKind::MACRO_RULES
            )
        }) {
            return None;
        }
        let roots = if let Some(matching) = ast::MatchExpr::cast(node.clone()) {
            matching
                .match_arm_list()?
                .arms()
                .filter_map(|arm| arm.pat())
                .collect::<Vec<_>>()
        } else if let Some(binding) = ast::LetStmt::cast(node.clone()) {
            vec![binding.pat()?]
        } else if let Some(condition) = ast::LetExpr::cast(node.clone()) {
            vec![condition.pat()?]
        } else if let Some(parameter) = ast::Param::cast(node.clone()) {
            vec![parameter.pat()?]
        } else {
            return None;
        };
        let patterns = roots
            .iter()
            .flat_map(|root| {
                std::iter::once(root.syntax().clone()).chain(root.syntax().descendants())
            })
            .filter_map(|node| ast::Pat::cast(node).map(|pat| pat.syntax().text_range()))
            .map(|range| Pattern {
                range,
                shared: crate::ask(range, Want::PatternAdjustment(PatternReference::Shared)),
                mutable: crate::ask(range, Want::PatternAdjustment(PatternReference::Mutable)),
            })
            .collect::<Vec<_>>();
        (!patterns.is_empty()).then_some(Self {
            range: node.text_range(),
            patterns,
        })
    }

    #[must_use]
    pub const fn range(&self) -> TextRange {
        self.range
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        self.patterns
            .iter()
            .flat_map(|pattern| [pattern.shared, pattern.mutable])
            .collect()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.patterns.iter().find_map(|pattern| {
            let reported = if facts.holds(pattern.shared.span, pattern.shared.want) {
                true
            } else if facts.holds(pattern.mutable.span, pattern.mutable.want) {
                true
            } else {
                false
            };
            reported.then_some(Candidate {
                lint: &LINT,
                range: pattern.range,
                message: "type of pattern does not match the expression type",
            })
        })
    }
}

#[cfg(test)]
#[path = "tests/pattern_type_mismatch.rs"]
mod tests;

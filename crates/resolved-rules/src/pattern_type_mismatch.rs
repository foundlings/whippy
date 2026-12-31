use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::pattern_type_mismatch",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone)]
struct Pattern {
    range: TextRange,
    ask: Ask,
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
            .flat_map(|root| root.syntax().descendants())
            .filter_map(|node| ast::Pat::cast(node))
            .filter_map(|pat| {
                if matches!(&pat, ast::Pat::WildcardPat(_)) {
                    return None;
                }
                if let ast::Pat::IdentPat(binding) = &pat
                    && binding.pat().is_none()
                {
                    return None;
                }
                let query_range = if let ast::Pat::OrPat(alternatives) = &pat {
                    alternatives.pats().next()?.syntax().text_range()
                } else {
                    pat.syntax().text_range()
                };
                Some(Pattern {
                    range: pat.syntax().text_range(),
                    ask: crate::ask(query_range, Want::PatternAdjustment),
                })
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
        self.patterns.iter().map(|pattern| pattern.ask).collect()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.patterns.iter().find_map(|pattern| {
            facts
                .holds(pattern.ask.span, pattern.ask.want)
                .then_some(Candidate {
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

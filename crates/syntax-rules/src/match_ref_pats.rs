//! Lift the explicit reference out of each arm of a reference match.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::match_ref_pats",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub struct ReferenceMatch {
    pub range: TextRange,
    subject: Subject,
}

enum Subject {
    ExplicitBorrow,
    ResolvedReference(Span),
}

impl ReferenceMatch {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::MatchExpr::can_cast(node.kind()) {
            return None;
        }
        let matching = ast::MatchExpr::cast(node.clone())?;
        #[derive(PartialEq, Eq)]
        enum References {
            None,
            One,
            Multiple,
        }
        let mut references = References::None;
        for arm in crate::pattern_sites::complete_arms(&matching)?.arms() {
            if crate::pattern_sites::conditional(&arm) {
                return None;
            }
            arm.expr()?;
            let pattern = crate::pattern_sites::unparenthesized(arm.pat()?)?;
            if matches!(pattern, ast::Pat::RefPat(_)) {
                references = match references {
                    References::None => References::One,
                    References::One | References::Multiple => References::Multiple,
                };
            } else if !matches!(pattern, ast::Pat::WildcardPat(_)) {
                return None;
            }
        }
        if references != References::Multiple {
            return None;
        }
        let expression = matching.expr()?;
        let range = expression.syntax().text_range();
        let mut unwrapped = expression;
        while let ast::Expr::ParenExpr(paren) = unwrapped {
            unwrapped = paren.expr()?;
        }
        let subject = if matches!(unwrapped, ast::Expr::RefExpr(_)) {
            Subject::ExplicitBorrow
        } else {
            Subject::ResolvedReference(Span {
                start: range.start().into(),
                end: range.end().into(),
            })
        };
        Some(Self {
            range: crate::pattern_sites::match_range(&matching)?,
            subject,
        })
    }

    #[must_use]
    pub fn question(&self) -> Option<Ask> {
        match self.subject {
            Subject::ExplicitBorrow => None,
            Subject::ResolvedReference(span) => Some(Ask {
                span,
                want: Want::Type,
            }),
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if let Some(Ask { span, want }) = self.question()
            && !matches!(
                facts.answer(span, want),
                Some(Answer::Type(Type::Reference(_)))
            )
        {
            return None;
        }
        let message = match self.subject {
            Subject::ExplicitBorrow => {
                "you don't need to add `&` to both the expression and the patterns"
            },
            Subject::ResolvedReference(_) => "you don't need to add `&` to all patterns",
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

#[cfg(test)]
#[path = "tests/match_ref_pats.rs"]
mod tests;

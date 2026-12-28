//! Recognize the two-arm matches that can be represented by a boolean branch.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, LiteralKind},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::match_bool",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct BooleanMatch {
    pub range: TextRange,
    subject: Subject,
}

enum Subject {
    KnownBoolean,
    RequiresType(Span),
}

impl BooleanMatch {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::MatchExpr::can_cast(node.kind()) {
            return None;
        }
        let matching = ast::MatchExpr::cast(node.clone())?;
        let mut arms = crate::pattern_sites::complete_arms(&matching)?.arms();
        let first = arms.next()?;
        let second = arms.next()?;
        if arms.next().is_some()
            || [&first, &second]
                .into_iter()
                .any(crate::pattern_sites::conditional)
        {
            return None;
        }
        for arm in [first, second] {
            arm.expr()?;
            let pattern = crate::pattern_sites::unparenthesized(arm.pat()?)?;
            if !matches!(pattern, ast::Pat::WildcardPat(_))
                && !matches!(pattern, ast::Pat::LiteralPat(literal)
                    if matches!(literal.literal()?.kind(), LiteralKind::Bool(_)))
            {
                return None;
            }
        }
        let expression = matching.expr()?;
        let range = expression.syntax().text_range();
        let subject = if definitely_boolean(expression) {
            Subject::KnownBoolean
        } else {
            Subject::RequiresType(Span {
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
            Subject::KnownBoolean => None,
            Subject::RequiresType(span) => Some(Ask {
                span,
                want: Want::Boolean,
            }),
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if let Some(Ask { span, want }) = self.question()
            && !matches!(facts.answer(span, want), Some(Answer::Holds(true)))
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "`match` on a boolean expression",
        })
    }
}

fn definitely_boolean(mut expression: ast::Expr) -> bool {
    use ast::{BinaryOp, UnaryOp};
    loop {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "other expressions need a type answer"
        )]
        match expression {
            ast::Expr::Literal(literal) => return matches!(literal.kind(), LiteralKind::Bool(_)),
            ast::Expr::BinExpr(binary) => {
                return matches!(
                    binary.op_kind(),
                    Some(BinaryOp::CmpOp(_) | BinaryOp::LogicOp(_))
                );
            },
            ast::Expr::ParenExpr(paren) => {
                let Some(inner) = paren.expr() else {
                    return false;
                };
                expression = inner;
            },
            ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(UnaryOp::Not) => {
                let Some(inner) = prefix.expr() else {
                    return false;
                };
                expression = inner;
            },
            _ => return false,
        }
    }
}

#[cfg(test)]
#[path = "tests/match_bool.rs"]
mod tests;

//! Detect one-arm matches that bind data or run an unconditional body.
use crate::pattern_sites::{initializer_owner, local_range, sole_arm, unparenthesized};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::match_single_binding",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub struct SingleBinding {
    pub range: TextRange,
    source: Rewrite,
}

enum Rewrite {
    DiscardPure,
    DiscardWithEffects,
    Binding(Span),
    Assignment(Span),
}

impl SingleBinding {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::MatchExpr::can_cast(node.kind()) {
            return None;
        }
        let matching = ast::MatchExpr::cast(node.clone())?;
        let arm = sole_arm(&matching)?;
        let pattern = unparenthesized(arm.pat()?)?;
        let expression = matching.expr()?;
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "other patterns need an exhaustiveness proof"
        )]
        let empty = match &pattern {
            ast::Pat::WildcardPat(_) => true,
            ast::Pat::TuplePat(tuple) => tuple.fields().next().is_none(),
            ast::Pat::RecordPat(_) | ast::Pat::IdentPat(_) => false,
            _ => return None,
        };
        if empty {
            let source = if trivial_scrutinee(&expression) {
                Rewrite::DiscardPure
            } else {
                Rewrite::DiscardWithEffects
            };
            return Some(Self {
                range: crate::pattern_sites::match_range(&matching)?,
                source,
            });
        }
        let pattern_range = pattern.syntax().text_range();
        let span = Span {
            start: pattern_range.start().into(),
            end: pattern_range.end().into(),
        };
        if let Some(range) = enclosing_assignment(node) {
            return Some(Self {
                range,
                source: Rewrite::Assignment(span),
            });
        }
        let range = match initializer_owner(node) {
            Some(local) => local_range(&local)?,
            None => crate::pattern_sites::match_range(&matching)?,
        };
        Some(Self {
            range,
            source: Rewrite::Binding(span),
        })
    }

    #[must_use]
    pub fn question(&self) -> Option<Ask> {
        let span = match self.source {
            Rewrite::Binding(span) | Rewrite::Assignment(span) => span,
            Rewrite::DiscardPure | Rewrite::DiscardWithEffects => return None,
        };
        Some(Ask {
            span,
            want: Want::IrrefutableBindingPattern,
        })
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if let Some(Ask { span, want }) = self.question()
            && !matches!(facts.answer(span, want), Some(Answer::Holds(true)))
        {
            return None;
        }
        let message = match self.source {
            Rewrite::DiscardPure => "this match could be replaced by its body itself",
            Rewrite::DiscardWithEffects => "this match could be replaced by its scrutinee and body",
            Rewrite::Binding(_) => "this match could be written as a `let` statement",
            Rewrite::Assignment(_) => "this assignment could be simplified",
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

fn enclosing_assignment(node: &SyntaxNode) -> Option<TextRange> {
    let child = node
        .ancestors()
        .take_while(|ancestor| ancestor == node || ast::ParenExpr::can_cast(ancestor.kind()))
        .last()?;
    let assignment = ast::BinExpr::cast(child.parent()?)?;
    if assignment.op_kind()? != (ast::BinaryOp::Assignment { op: None })
        || assignment.rhs()?.syntax() != &child
    {
        return None;
    }
    Some(assignment.syntax().text_range())
}

fn trivial_scrutinee(expression: &ast::Expr) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other scrutinees may have effects"
    )]
    match expression {
        ast::Expr::PathExpr(_) | ast::Expr::Literal(_) => true,
        ast::Expr::TupleExpr(tuple) => tuple.fields().all(|field| trivial_scrutinee(&field)),
        ast::Expr::ParenExpr(paren) => paren.expr().is_some_and(|inner| trivial_scrutinee(&inner)),
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/match_single_binding.rs"]
mod tests;

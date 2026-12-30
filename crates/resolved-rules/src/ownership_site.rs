use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, CloneEffect, Facts, Want};
use whippy_levels::Lint;

enum Requirement {
    Direct(Want),
    Conversion(CloneEffect),
    Projected(whippy_evidence::Span, String),
}

/// A written location and its semantic question can use different spans.
pub struct Site {
    pub range: TextRange,
    pub lint: &'static Lint<'static>,
    asked: TextRange,
    requirement: Requirement,
    message: &'static str,
}

impl Site {
    #[must_use]
    pub fn projected(node: &SyntaxNode, value: &ast::Expr, lint: &'static Lint<'static>) -> Self {
        Self {
            range: crate::code_range(&grouped(node)),
            lint,
            asked: node.text_range(),
            requirement: Requirement::Projected(
                crate::span(value.syntax().text_range()),
                value.syntax().text().to_string(),
            ),
            message: "immediately dereferencing a reference",
        }
    }

    #[must_use]
    pub fn projected_edit(&self, facts: &Facts) -> Option<(Candidate, String)> {
        use whippy_evidence::BorrowProjection;
        let Requirement::Projected(_, text) = &self.requirement else {
            return None;
        };
        let ask = self.question();
        let Answer::ProjectedBorrow(projection) = facts.answer(ask.span, ask.want)? else {
            return None;
        };
        let replacement = match projection {
            BorrowProjection::Plain => text.to_owned(),
            BorrowProjection::ExplicitDeref if self.asked == self.range => format!("*{text}"),
            BorrowProjection::ExplicitDeref => format!("(*{text})"),
            BorrowProjection::DelayedDeref => return None,
        };
        Some((
            Candidate {
                range: self.range,
                lint: self.lint,
                message: self.message,
            },
            replacement,
        ))
    }

    pub(crate) fn new(
        node: &SyntaxNode,
        target: &SyntaxNode,
        lint: &'static Lint<'static>,
        want: Want,
        message: &'static str,
    ) -> Self {
        Self {
            range: crate::code_range(target),
            lint,
            asked: node.text_range(),
            requirement: Requirement::Direct(want),
            message,
        }
    }

    pub(crate) fn conversion(
        node: &SyntaxNode,
        lint: &'static Lint<'static>,
        effect: CloneEffect,
        message: &'static str,
    ) -> Self {
        Self {
            range: crate::code_range(&grouped(node)),
            lint,
            asked: node.text_range(),
            requirement: Requirement::Conversion(effect),
            message,
        }
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        let want = match self.requirement {
            Requirement::Projected(span, _) => Want::ProjectedBorrow(span),
            Requirement::Direct(want) => want,
            Requirement::Conversion(_) => Want::CloneConversion,
        };
        crate::ask(self.asked, want)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.question();
        let answer = facts.answer(ask.span, ask.want)?;
        let range = match (&self.requirement, answer) {
            (Requirement::Conversion(expected), Answer::CloneEffect(actual))
                if expected == actual =>
            {
                self.range
            },
            (Requirement::Direct(_), Answer::Holds(true)) => self.range,
            (Requirement::Direct(_), Answer::Spans(spans)) => {
                let [span] = spans.as_slice() else {
                    return None;
                };
                if span.end < span.start {
                    return None;
                }
                let range = TextRange::new(span.start.into(), span.end.into());
                if !self.range.contains_range(range) {
                    return None;
                }
                range
            },
            _ => return None,
        };
        Some(Candidate {
            lint: self.lint,
            range,
            message: self.message,
        })
    }
}

pub(crate) fn ungroup(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(group) = expression {
        expression = group.expr()?;
    }
    Some(expression)
}

pub(crate) fn outside_group(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.ancestors()
        .skip(1)
        .find(|parent| !ast::ParenExpr::can_cast(parent.kind()))
}

pub(crate) fn grouped(node: &SyntaxNode) -> SyntaxNode {
    node.ancestors()
        .skip(1)
        .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
        .last()
        .unwrap_or_else(|| node.clone())
}

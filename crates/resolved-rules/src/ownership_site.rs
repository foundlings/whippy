use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::Lint;

/// A written location and its semantic question can use different spans.
pub struct Site {
    pub range: TextRange,
    pub lint: &'static Lint<'static>,
    asked: TextRange,
    want: Want,
    message: &'static str,
}

impl Site {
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
            want,
            message,
        }
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.asked, self.want)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.question();
        let answer = facts.answer(ask.span, ask.want)?;
        let range = if let Answer::Holds(true) = answer {
            self.range
        } else if let Answer::Spans(spans) = answer {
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
        } else {
            return None;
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

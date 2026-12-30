//! Shared written tail expressions in the arms of a tail-position match.
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::branches_sharing_code",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct MatchTail {
    pub range: TextRange,
}

impl MatchTail {
    #[must_use]
    pub fn lower(expression: &ast::MatchExpr) -> Option<Self> {
        let owner = ast::StmtList::cast(expression.syntax().parent()?)?;
        if owner.tail_expr()?.syntax() != expression.syntax() {
            return None;
        }
        let arms = expression.match_arm_list()?;
        let mut any_statements = false;
        let mut first_tail: Option<ast::Expr> = None;
        for arm in arms.arms() {
            let ast::Expr::BlockExpr(block) = arm.expr()? else {
                return None;
            };
            let statements = block.stmt_list()?;
            let tail = statements.tail_expr()?;
            if tail
                .syntax()
                .descendants()
                .any(|node| ast::MacroCall::can_cast(node.kind()))
            {
                return None;
            }
            any_statements |= statements.statements().next().is_some();
            if let Some(first) = &first_tail {
                if !crate::if_same_then_else::same_tokens(first.syntax(), tail.syntax()) {
                    return None;
                }
            } else {
                if matches!(&tail, ast::Expr::TupleExpr(tuple) if tuple.fields().next().is_none()) {
                    return None;
                }
                first_tail = Some(tail);
            }
        }
        (any_statements && arms.arms().nth(1).is_some()).then_some(Self {
            range: expression.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::SharedMatchTail,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.question();
        matches!(facts.answer(ask.span, ask.want), Some(Answer::Holds(true))).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "all match arms end with the same expression",
        })
    }
}

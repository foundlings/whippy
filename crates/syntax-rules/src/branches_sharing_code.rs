//! Candidate lowering for shared written code in if and match branches.
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, SharedIf, Span, Want};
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

/// A complete written if chain with a syntactically shared prefix or suffix.
pub struct IfBranches {
    pub range: TextRange,
    pub masks_identical: bool,
    start: ra_ap_syntax::TextSize,
}

impl IfBranches {
    #[must_use]
    pub fn lower(expression: &ast::IfExpr) -> Option<Self> {
        if expression
            .syntax()
            .parent()
            .and_then(ast::IfExpr::cast)
            .and_then(|parent| parent.else_branch())
            .is_some_and(|branch| {
                matches!(branch,
                ast::ElseBranch::IfExpr(other) if other == *expression)
            })
        {
            return None;
        }

        let mut branches = Vec::new();
        let mut current = expression.clone();
        let mut masks_identical = false;
        loop {
            masks_identical |= crate::if_same_then_else::check(&current).is_some();
            branches.push(current.then_branch()?.stmt_list()?);
            match current.else_branch()? {
                ast::ElseBranch::IfExpr(next) => current = next,
                ast::ElseBranch::Block(last) => {
                    branches.push(last.stmt_list()?);
                    break;
                },
            }
        }
        let (first, rest) = branches.split_first()?;
        let has_prefix = first.statements().next().is_some_and(|statement| {
            rest.iter().all(|block| {
                block.statements().next().is_some_and(|other| {
                    crate::if_same_then_else::same_tokens(statement.syntax(), other.syntax())
                })
            })
        });
        let has_suffix = match first.tail_expr() {
            Some(tail) => rest.iter().all(|block| {
                block.tail_expr().is_some_and(|other| {
                    crate::if_same_then_else::same_tokens(tail.syntax(), other.syntax())
                })
            }),
            None => first.statements().last().is_some_and(|statement| {
                rest.iter().all(|block| {
                    block.tail_expr().is_none()
                        && block.statements().last().is_some_and(|other| {
                            crate::if_same_then_else::same_tokens(
                                statement.syntax(),
                                other.syntax(),
                            )
                        })
                })
            }),
        };
        let mut first = expression.if_token()?;
        let mut previous = first.prev_token();
        while let Some(token) = previous {
            if token.text().contains('\n') {
                break;
            }
            previous = token.prev_token();
            if !token.kind().is_trivia() {
                first = token;
            }
        }
        (has_prefix || has_suffix).then_some(Self {
            start: first.text_range().start(),
            range: expression.syntax().text_range(),
            masks_identical,
        })
    }
}

impl IfBranches {
    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::SharedIfBranches,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.question();
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Unrelated semantic answers cannot prove a shared branch"
        )]
        let (range, message) = match facts.answer(ask.span, ask.want)? {
            Answer::SharedIf(SharedIf::Prefix) => (
                TextRange::new(self.start, self.range.end()),
                "all if blocks contain the same code at the start",
            ),
            Answer::SharedIf(SharedIf::Both) => (
                TextRange::new(self.start, self.range.end()),
                "all if blocks contain the same code at both the start and the end",
            ),
            Answer::SharedIf(SharedIf::Suffix(span)) => (
                TextRange::new(span.start.into(), span.end.into()),
                "all if blocks contain the same code at the end",
            ),
            _ => return None,
        };
        Some(Candidate {
            lint: &LINT,
            range,
            message,
        })
    }
}

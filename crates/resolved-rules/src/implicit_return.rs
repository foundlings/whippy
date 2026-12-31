use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::implicit_return",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    queried: TextRange,
}

impl Site {
    pub fn function(function: &ast::Fn) -> Vec<Self> {
        if function.ret_type().is_none() {
            return Vec::new();
        }
        let Some(body) = function.body() else {
            return Vec::new();
        };
        let Some(tail) = body
            .stmt_list()
            .and_then(|statements| statements.tail_expr())
        else {
            return Vec::new();
        };
        let mut sites = Vec::new();
        leaves(tail, &mut sites);
        sites
    }

    pub fn closure(closure: &ast::ClosureExpr) -> Vec<Self> {
        let Some(body) = closure.body() else {
            return Vec::new();
        };
        let mut sites = Vec::new();
        leaves(body, &mut sites);
        sites
    }

    #[must_use]
    pub fn asks(self) -> [Ask; 2] {
        [
            crate::ask(self.queried, Want::Unit),
            crate::ask(self.queried, Want::Type),
        ]
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let [unit, typed] = self.asks();
        if !matches!(
            facts.answer(unit.span, unit.want),
            Some(Answer::Holds(false))
        ) {
            return None;
        }
        let Some(Answer::Type(ty)) = facts.answer(typed.span, typed.want) else {
            return None;
        };
        if matches!(ty, Type::Never | Type::Unknown) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "missing `return` statement",
        })
    }

    #[must_use]
    pub fn unresolved(self, facts: &Facts) -> bool {
        let [unit, typed] = self.asks();
        let type_known = matches!(
            facts.answer(typed.span, typed.want),
            Some(Answer::Type(
                Type::Integer(_)
                    | Type::Float(_)
                    | Type::Adt { .. }
                    | Type::Reference(_)
                    | Type::Never
                    | Type::EmptyEnum
                    | Type::Other
            ))
        );
        match facts.answer(unit.span, unit.want) {
            Some(Answer::Holds(true)) => false,
            Some(Answer::Holds(false)) => !type_known,
            _ => true,
        }
    }
}

fn leaves(expression: ast::Expr, sites: &mut Vec<Site>) {
    match expression {
        ast::Expr::BlockExpr(block) => {
            if let Some(tail) = block
                .stmt_list()
                .and_then(|statements| statements.tail_expr())
            {
                leaves(tail, sites);
            }
        },
        ast::Expr::IfExpr(branch) => {
            let Some(other) = branch.else_branch() else {
                return;
            };
            if let Some(tail) = branch
                .then_branch()
                .and_then(|block| block.stmt_list())
                .and_then(|statements| statements.tail_expr())
            {
                leaves(tail, sites);
            }
            match other {
                ast::ElseBranch::Block(block) => {
                    if let Some(tail) = block
                        .stmt_list()
                        .and_then(|statements| statements.tail_expr())
                    {
                        leaves(tail, sites);
                    }
                },
                ast::ElseBranch::IfExpr(nested) => leaves(ast::Expr::IfExpr(nested), sites),
            }
        },
        ast::Expr::MatchExpr(matching) => {
            if let Some(arms) = matching.match_arm_list() {
                for arm in arms.arms() {
                    if let Some(expression) = arm.expr() {
                        leaves(expression, sites);
                    }
                }
            }
        },
        ast::Expr::AwaitExpr(awaited) => {
            if let Some(expression) = awaited.expr() {
                sites.push(Site {
                    range: expression.syntax().text_range(),
                    queried: awaited.syntax().text_range(),
                });
            }
        },
        ast::Expr::ReturnExpr(_) | ast::Expr::LoopExpr(_) | ast::Expr::MacroExpr(_) => {},
        expression => sites.push(Site {
            range: expression.syntax().text_range(),
            queried: expression.syntax().text_range(),
        }),
    }
}

#[cfg(test)]
#[path = "tests/implicit_return.rs"]
mod tests;

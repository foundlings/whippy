use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasLoopBody};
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
        ast::Expr::LoopExpr(looping) => {
            loop_returns(looping.syntax(), looping.loop_body(), sites);
        },
        ast::Expr::ForExpr(looping) => {
            loop_returns(looping.syntax(), looping.loop_body(), sites);
        },
        ast::Expr::WhileExpr(looping) => {
            loop_returns(looping.syntax(), looping.loop_body(), sites);
        },
        ast::Expr::ReturnExpr(_) | ast::Expr::MacroExpr(_) => {},
        expression => sites.push(Site {
            range: expression.syntax().text_range(),
            queried: expression.syntax().text_range(),
        }),
    }
}

fn loop_returns(target: &SyntaxNode, body: Option<ast::BlockExpr>, sites: &mut Vec<Site>) {
    let Some(body) = body else {
        return;
    };
    for node in body.syntax().descendants() {
        let Some(jump) = ast::BreakExpr::cast(node) else {
            continue;
        };
        if !targets_loop(&jump, target) {
            continue;
        }
        let Some(value) = jump.expr() else {
            continue;
        };
        sites.push(Site {
            range: jump.syntax().text_range(),
            queried: value.syntax().text_range(),
        });
    }
}

fn targets_loop(jump: &ast::BreakExpr, target: &SyntaxNode) -> bool {
    let label = jump
        .lifetime()
        .map(|lifetime| lifetime.syntax().text().to_string());
    for node in jump.syntax().ancestors() {
        if let Some(block) = ast::BlockExpr::cast(node.clone()) {
            if block.async_token().is_some() {
                return false;
            }
            if let Some(label) = &label
                && block.label().is_some_and(|candidate| {
                    candidate
                        .lifetime()
                        .is_some_and(|name| name.syntax().text() == label.as_str())
                })
            {
                return false;
            }
            continue;
        }
        if ast::ClosureExpr::can_cast(node.kind()) || ast::Fn::can_cast(node.kind()) {
            return false;
        }
        let is_loop = ast::LoopExpr::can_cast(node.kind())
            || ast::ForExpr::can_cast(node.kind())
            || ast::WhileExpr::can_cast(node.kind());
        if !is_loop {
            continue;
        }
        if let Some(label) = &label {
            let loop_label = if let Some(looping) = ast::LoopExpr::cast(node.clone()) {
                looping.label()
            } else if let Some(looping) = ast::ForExpr::cast(node.clone()) {
                looping.label()
            } else {
                ast::WhileExpr::cast(node.clone()).and_then(|looping| looping.label())
            };
            if !loop_label.is_some_and(|candidate| {
                candidate
                    .lifetime()
                    .is_some_and(|name| name.syntax().text() == label.as_str())
            }) {
                continue;
            }
        }
        return node == *target;
    }
    false
}

#[cfg(test)]
#[path = "tests/implicit_return.rs"]
mod tests;

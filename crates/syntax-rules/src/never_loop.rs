//! Find written loops whose body exits before reaching the next iteration.
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList, HasLoopBody},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::never_loop",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Flow {
    Exit,
    Next,
    Back,
    NextOrBack,
}

impl Flow {
    fn then(self, next: impl FnOnce() -> Self) -> Self {
        match self {
            Self::Exit | Self::Back => self,
            Self::Next => next(),
            Self::NextOrBack => Self::Back.either(next()),
        }
    }

    fn either(self, other: Self) -> Self {
        match (self, other) {
            (Self::Exit, other) | (other, Self::Exit) => other,
            (Self::NextOrBack, _)
            | (_, Self::NextOrBack)
            | (Self::Next, Self::Back)
            | (Self::Back, Self::Next) => Self::NextOrBack,
            (Self::Next, Self::Next) => Self::Next,
            (Self::Back, Self::Back) => Self::Back,
        }
    }
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let (body, label) = if let Some(looping) = ast::LoopExpr::cast(node.clone()) {
        (looping.loop_body()?, looping.label())
    } else if let Some(looping) = ast::ForExpr::cast(node.clone()) {
        (looping.loop_body()?, looping.label())
    } else {
        let looping = ast::WhileExpr::cast(node.clone())?;
        (looping.loop_body()?, looping.label())
    };
    let label = label.and_then(|label| label.lifetime());
    let target = label
        .as_ref()
        .map(|label| label.syntax().text().to_string());
    (block(&body, target.as_deref()) == Flow::Exit).then_some(Candidate {
        lint: &LINT,
        range: super::item_span(node)?,
        message: "this loop never actually loops",
    })
}

fn block(body: &ast::BlockExpr, target: Option<&str>) -> Flow {
    let Some(statements) = body.stmt_list() else {
        return Flow::NextOrBack;
    };
    let flow = statements.statements().fold(Flow::Next, |flow, statement| {
        flow.then(|| match statement {
            ast::Stmt::ExprStmt(stmt) => optional(stmt.expr(), target),
            ast::Stmt::LetStmt(stmt) if !crate::pattern_sites::conditional(&stmt) => {
                optional(stmt.initializer(), target).then(|| {
                    stmt.let_else()
                        .and_then(|els| els.block_expr())
                        .map_or(Flow::Next, |els| Flow::Next.either(block(&els, target)))
                })
            },
            ast::Stmt::Item(ast::Item::MacroCall(_)) | ast::Stmt::LetStmt(_) => Flow::NextOrBack,
            ast::Stmt::Item(_) => Flow::Next,
        })
    });
    flow.then(|| optional(statements.tail_expr(), target))
}

fn optional(expr: Option<ast::Expr>, target: Option<&str>) -> Flow {
    expr.map_or(Flow::Next, |expr| expression(expr, target))
}

fn sequence(exprs: impl Iterator<Item = ast::Expr>, target: Option<&str>) -> Flow {
    exprs.fold(Flow::Next, |flow, expr| {
        flow.then(|| expression(expr, target))
    })
}

fn nested_loop(node: &SyntaxNode) -> Flow {
    // A labeled transfer in a nested loop or its generated code can reach the
    // surrounding loop. Treat that possibility as a reachable back edge.
    if node.descendants().any(|child| {
        ast::MacroExpr::can_cast(child.kind())
            || ast::MacroCall::can_cast(child.kind())
            || ast::ContinueExpr::cast(child.clone())
                .and_then(|expr| expr.lifetime())
                .is_some()
            || ast::BreakExpr::cast(child)
                .and_then(|expr| expr.lifetime())
                .is_some()
    }) {
        Flow::NextOrBack
    } else {
        Flow::Next
    }
}

fn exits_block(jump: &ast::BreakExpr, label: &ast::Lifetime) -> bool {
    jump.syntax()
        .ancestors()
        .find_map(|node| {
            if let Some(block) = ast::BlockExpr::cast(node.clone())
                && block
                    .label()
                    .and_then(|label| label.lifetime())
                    .is_some_and(|candidate| candidate.syntax().text() == label.syntax().text())
            {
                return Some(true);
            }
            let loop_label = ast::LoopExpr::cast(node.clone())
                .and_then(|looping| looping.label())
                .or_else(|| ast::ForExpr::cast(node.clone()).and_then(|looping| looping.label()))
                .or_else(|| ast::WhileExpr::cast(node).and_then(|looping| looping.label()));
            loop_label
                .and_then(|label| label.lifetime())
                .filter(|candidate| candidate.syntax().text() == label.syntax().text())
                .map(|_| false)
        })
        .unwrap_or(true)
}

fn expression(expr: ast::Expr, target: Option<&str>) -> Flow {
    use ast::{BlockModifier, Expr};
    if crate::pattern_sites::conditional(&expr) {
        return Flow::NextOrBack;
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "ordinary expressions evaluate their written children"
    )]
    match expr {
        Expr::ContinueExpr(jump) => {
            if jump
                .lifetime()
                .is_none_or(|label| target.is_some_and(|name| label.syntax().text() == name))
            {
                Flow::Back
            } else {
                Flow::Exit
            }
        },
        Expr::BreakExpr(jump) => optional(jump.expr(), target).then(|| {
            if jump
                .lifetime()
                .is_some_and(|label| exits_block(&jump, &label))
            {
                Flow::NextOrBack
            } else {
                Flow::Exit
            }
        }),
        Expr::ReturnExpr(jump) => optional(jump.expr(), target).then(|| Flow::Exit),
        Expr::IfExpr(branch) => optional(branch.condition(), target).then(|| {
            let left = branch
                .then_branch()
                .map_or(Flow::Next, |body| block(&body, target));
            let right = match branch.else_branch() {
                Some(ast::ElseBranch::Block(body)) => block(&body, target),
                Some(ast::ElseBranch::IfExpr(other)) => expression(Expr::IfExpr(other), target),
                None => Flow::Next,
            };
            left.either(right)
        }),
        Expr::MatchExpr(matching) => optional(matching.expr(), target).then(|| {
            let Some(arms) = crate::pattern_sites::complete_arms(&matching) else {
                return Flow::NextOrBack;
            };
            arms.arms().fold(Flow::Exit, |flow, arm| {
                if crate::pattern_sites::conditional(&arm) {
                    return flow.either(Flow::NextOrBack);
                }
                let guard = arm.guard().and_then(|guard| guard.condition());
                flow.either(optional(guard, target).then(|| optional(arm.expr(), target)))
            })
        }),
        Expr::BlockExpr(body) => match body.modifier() {
            Some(
                BlockModifier::Async(_)
                | BlockModifier::Const(_)
                | BlockModifier::Gen(_)
                | BlockModifier::AsyncGen(_),
            ) => Flow::Next,
            Some(BlockModifier::Try { .. }) => Flow::NextOrBack,
            Some(BlockModifier::Label(_) | BlockModifier::Unsafe(_)) | None => block(&body, target),
        },
        Expr::BinExpr(binary) if matches!(binary.op_kind(), Some(ast::BinaryOp::LogicOp(_))) => {
            optional(binary.lhs(), target)
                .then(|| Flow::Next.either(optional(binary.rhs(), target)))
        },
        Expr::BinExpr(binary)
            if matches!(binary.op_kind(), Some(ast::BinaryOp::Assignment { .. })) =>
        {
            optional(binary.rhs(), target).then(|| optional(binary.lhs(), target))
        },
        Expr::ClosureExpr(_) => Flow::Next,
        Expr::LoopExpr(_) | Expr::ForExpr(_) | Expr::WhileExpr(_) => nested_loop(expr.syntax()),
        Expr::MacroExpr(_) => Flow::NextOrBack,
        Expr::CallExpr(call) => optional(call.expr(), target).then(|| {
            sequence(
                call.arg_list().into_iter().flat_map(|args| args.args()),
                target,
            )
        }),
        Expr::MethodCallExpr(call) => optional(call.receiver(), target).then(|| {
            sequence(
                call.arg_list().into_iter().flat_map(|args| args.args()),
                target,
            )
        }),
        Expr::RecordExpr(record) => sequence(
            record
                .record_expr_field_list()
                .into_iter()
                .flat_map(|fields| {
                    fields
                        .fields()
                        .filter_map(|field| field.expr())
                        .chain(fields.spread())
                }),
            target,
        ),
        _ => sequence(expr.syntax().children().filter_map(Expr::cast), target),
    }
}

#[cfg(test)]
#[path = "tests/never_loop.rs"]
mod tests;

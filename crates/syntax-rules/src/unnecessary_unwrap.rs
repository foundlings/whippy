//! Warn when a direct standard variant check proves the following unwrap.
pub mod checked;
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_unwrap",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    check: Ask,
    unwrap: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let branch = ast::IfExpr::cast(node.clone())?;
        let condition = support::plain_expr(branch.condition()?)?;
        let ast::Expr::MethodCallExpr(check) = condition else {
            return None;
        };
        let name = check.name_ref()?;
        let checked_name = name.text();
        let (check_item, unwrap_name, unwrap_item) = match checked_name {
            "is_some" => (
                StandardItem::OptionIsSome,
                "unwrap",
                StandardItem::OptionUnwrap,
            ),
            "is_ok" => (
                StandardItem::ResultIsOk,
                "unwrap",
                StandardItem::ResultUnwrap,
            ),
            "is_err" => (
                StandardItem::ResultIsErr,
                "unwrap_err",
                StandardItem::ResultUnwrapErr,
            ),
            _ => return None,
        };
        if check.arg_list()?.args().next().is_some() {
            return None;
        }
        let body = branch_value(branch.then_branch()?)?;
        let ast::Expr::MethodCallExpr(unwrapping) = body else {
            return None;
        };
        if unwrapping.name_ref()?.text() != unwrap_name
            || unwrapping.arg_list()?.args().next().is_some()
        {
            return None;
        }
        let checked_receiver = support::plain_expr(check.receiver()?)?;
        let unwrapped_receiver = support::plain_expr(unwrapping.receiver()?)?;
        if checked_receiver.syntax().text() != unwrapped_receiver.syntax().text() {
            return None;
        }
        Some(Self {
            range: unwrapping.syntax().text_range(),
            check: support::item(&check, check_item),
            unwrap: support::item(&unwrapping, unwrap_item),
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [self.check, self.unwrap].into_iter()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !self.questions().all(|ask| holds(facts, ask)) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "called `unwrap` after checking the value's variant",
        })
    }
}

pub struct CompoundSite {
    pub range: TextRange,
}

impl CompoundSite {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if !matches!(call.name_ref()?.text(), "unwrap" | "unwrap_err")
            || call.arg_list()?.args().next().is_some()
            || !call.receiver().is_some_and(|receiver| {
                matches!(support::plain_expr(receiver), Some(ast::Expr::PathExpr(_)))
            })
        {
            return None;
        }
        node.ancestors()
            .skip(1)
            .take_while(|node| {
                !ast::Item::can_cast(node.kind()) && !ast::ClosureExpr::can_cast(node.kind())
            })
            .filter_map(ast::IfExpr::cast)
            .filter_map(|branch| branch.condition())
            .any(|condition| {
                condition.syntax().descendants().any(|node| {
                    ast::BinExpr::cast(node).is_some_and(|binary| {
                        matches!(
                            binary.op_kind(),
                            Some(
                                ast::BinaryOp::LogicOp(_)
                                    | ast::BinaryOp::ArithOp(
                                        ast::ArithOp::BitAnd | ast::ArithOp::BitOr
                                    )
                            )
                        )
                    })
                })
            })
            .then_some(Self {
                range: node.text_range(),
            })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: crate::pattern_sites::span(self.range),
            want: Want::CompoundResultUnwrap,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        holds(facts, self.question()).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "called `unwrap` after checking the value's variant",
        })
    }
}

pub struct BorrowedSite {
    pub range: TextRange,
    receiver: String,
    guard: &'static str,
}

impl BorrowedSite {
    pub fn lower(node: &SyntaxNode) -> impl Iterator<Item = Self> {
        Self::branches(node).into_iter().flatten()
    }

    fn branches(node: &SyntaxNode) -> Option<impl Iterator<Item = Self>> {
        let branch = ast::IfExpr::cast(node.clone())?;
        let ast::Expr::MethodCallExpr(test) = support::plain_expr(branch.condition()?)? else {
            return None;
        };
        let guard = match test.name_ref()?.text() {
            "is_some" => "is_some",
            "is_ok" => "is_ok",
            _ => return None,
        };
        let ast::Expr::PathExpr(receiver) = support::plain_expr(test.receiver()?)? else {
            return None;
        };
        let name = receiver.path()?.as_single_name_ref()?;
        let otherwise = match branch.else_branch() {
            Some(ast::ElseBranch::Block(block)) => Some(block),
            _ => None,
        };
        Some(
            branch
                .then_branch()
                .into_iter()
                .chain(otherwise)
                .filter_map(move |block| Self::in_branch(&block, name.text(), guard)),
        )
    }

    fn in_branch(block: &ast::BlockExpr, name: &str, guard: &'static str) -> Option<Self> {
        let body = block.stmt_list()?;
        let first = body.statements().find(|stmt| {
            !matches!(stmt, ast::Stmt::LetStmt(local)
                if matches!(local.initializer(), Some(ast::Expr::Literal(_))))
        });
        let expression = match first {
            Some(ast::Stmt::ExprStmt(stmt)) => stmt.expr()?,
            Some(ast::Stmt::LetStmt(stmt)) => stmt.initializer()?,
            Some(ast::Stmt::Item(_)) => return None,
            None => body.tail_expr()?,
        };
        let ast::Expr::MethodCallExpr(unwrap) = support::plain_expr(expression)? else {
            return None;
        };
        if unwrap.name_ref()?.text() != "unwrap" || unwrap.arg_list()?.args().next().is_some() {
            return None;
        }
        let ast::Expr::MethodCallExpr(adapter) = support::plain_expr(unwrap.receiver()?)? else {
            return None;
        };
        if !matches!(adapter.name_ref()?.text(), "as_ref" | "as_mut")
            || adapter.arg_list()?.args().next().is_some()
        {
            return None;
        }
        let ast::Expr::PathExpr(receiver) = support::plain_expr(adapter.receiver()?)? else {
            return None;
        };
        if receiver.path()?.as_single_name_ref()?.text() != name {
            return None;
        }
        Some(Self {
            range: unwrap.syntax().text_range(),
            receiver: name.to_owned(),
            guard,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: crate::pattern_sites::span(self.range),
            want: Want::BorrowedUnwrap,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        holds(facts, self.question()).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "called `unwrap` after checking the value's variant",
        })
    }

    #[must_use]
    pub fn message(&self) -> String {
        format!(
            "called `unwrap` on `{}` after checking its variant with `{}`",
            self.receiver, self.guard
        )
    }
}

fn branch_value(block: ast::BlockExpr) -> Option<ast::Expr> {
    let statements = block.stmt_list()?;
    let mut values = statements.statements();
    if let Some(statement) = values.next() {
        if values.next().is_some() || statements.tail_expr().is_some() {
            return None;
        }
        let ast::Stmt::ExprStmt(statement) = statement else {
            return None;
        };
        return statement.expr();
    }
    support::plain_expr(ast::Expr::BlockExpr(block))
}

pub struct DirectSite {
    pub range: TextRange,
    receiver: String,
    guard: &'static str,
    method: &'static str,
}

impl DirectSite {
    pub fn lower(node: &SyntaxNode) -> impl Iterator<Item = Self> {
        Self::branches(node).into_iter().flatten()
    }

    fn branches(node: &SyntaxNode) -> Option<impl Iterator<Item = Self>> {
        let branch = ast::IfExpr::cast(node.clone())?;
        let ast::Expr::MethodCallExpr(test) = support::plain_expr(branch.condition()?)? else {
            return None;
        };
        let guard = match test.name_ref()?.text() {
            "is_some" => "is_some",
            "is_none" => "is_none",
            "is_ok" => "is_ok",
            "is_err" => "is_err",
            _ => return None,
        };
        let ast::Expr::PathExpr(receiver) = support::plain_expr(test.receiver()?)? else {
            return None;
        };
        let name = receiver.path()?.as_single_name_ref()?;
        let otherwise = match branch.else_branch() {
            Some(ast::ElseBranch::Block(block)) => Some(block),
            _ => None,
        };
        Some(
            branch
                .then_branch()
                .into_iter()
                .chain(otherwise)
                .filter_map(|block| block.stmt_list())
                .flat_map(|body| {
                    body.statements()
                        .filter_map(|stmt| {
                            let ast::Stmt::ExprStmt(stmt) = stmt else {
                                return None;
                            };
                            stmt.expr()
                        })
                        .chain(body.tail_expr())
                })
                .filter_map(move |expr| Self::from_expression(expr, name.text(), guard)),
        )
    }

    fn from_expression(expr: ast::Expr, name: &str, guard: &'static str) -> Option<Self> {
        let expr = support::plain_expr(expr)?;
        let expr = if let ast::Expr::BinExpr(assign) = expr {
            if assign.op_kind() != Some(ast::BinaryOp::Assignment { op: None })
                || !matches!(assign.lhs(), Some(ast::Expr::UnderscoreExpr(_)))
            {
                return None;
            }
            support::plain_expr(assign.rhs()?)?
        } else {
            expr
        };
        let ast::Expr::MethodCallExpr(call) = expr else {
            return None;
        };
        let method = match call.name_ref()?.text() {
            "unwrap" => "unwrap",
            "unwrap_err" => "unwrap_err",
            "expect" => "expect",
            _ => return None,
        };
        let ast::Expr::PathExpr(receiver) = support::plain_expr(call.receiver()?)? else {
            return None;
        };
        if receiver.path()?.as_single_name_ref()?.text() != name {
            return None;
        }
        Some(Self {
            range: call.syntax().text_range(),
            receiver: name.to_owned(),
            guard,
            method,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: crate::pattern_sites::span(self.range),
            want: Want::DirectGuardedExtraction,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        holds(facts, self.question()).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "called `unwrap` after checking the value's variant",
        })
    }

    #[must_use]
    pub fn message(&self) -> String {
        format!(
            "called `{}` on `{}` after checking its variant with `{}`",
            self.method, self.receiver, self.guard
        )
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_unwrap.rs"]
mod tests;

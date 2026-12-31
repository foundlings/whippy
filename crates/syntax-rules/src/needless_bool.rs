//! Recognize boolean branches and direct guards followed by a boolean tail.
use ra_ap_syntax::{
    AstNode, SyntaxKind, TextRange, ast,
    ast::{HasArgList, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_bool",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[derive(Clone)]
enum Branch {
    Value(bool),
    Return {
        value: bool,
        constructor: Option<TextRange>,
    },
}

fn boolean(expr: ast::Expr) -> Option<bool> {
    let ast::Expr::Literal(literal) = super::without_parens(expr)? else {
        return None;
    };
    let ast::LiteralKind::Bool(value) = literal.kind() else {
        return None;
    };
    Some(value)
}

fn contains_comment(block: &ast::BlockExpr) -> bool {
    block
        .syntax()
        .descendants_with_tokens()
        .any(|element| element.kind() == SyntaxKind::COMMENT)
}

fn span_has_comment(node: &ra_ap_syntax::SyntaxNode, range: TextRange) -> bool {
    std::iter::successors(node.first_token(), ra_ap_syntax::SyntaxToken::next_token)
        .take_while(|token| token.text_range().start() < range.end())
        .any(|token| {
            token.kind() == SyntaxKind::COMMENT && token.text_range().start() >= range.start()
        })
}

fn single_expression(block: &ast::BlockExpr) -> Option<ast::Expr> {
    let list = block.stmt_list()?;
    list.r_curly_token()?;
    let mut statements = list.statements();
    match (list.tail_expr(), statements.next()) {
        (Some(tail), None) => super::without_parens(tail),
        (None, Some(ast::Stmt::ExprStmt(statement))) if statements.next().is_none() => {
            let expr @ ast::Expr::ReturnExpr(_) = statement.expr()? else {
                return None;
            };
            Some(expr)
        },
        _ => None,
    }
}

fn outcome(block: &ast::BlockExpr) -> Option<Branch> {
    let expression = single_expression(block)?;
    let outcome = if let ast::Expr::ReturnExpr(result) = expression {
        if result.attrs().next().is_some() {
            return None;
        }
        let (constructor, value) = wrapped_boolean(result.expr()?)?;
        Branch::Return { value, constructor }
    } else {
        Branch::Value(boolean(expression)?)
    };
    (!contains_comment(block)).then_some(outcome)
}

fn preceding_if_body(previous: &ra_ap_syntax::SyntaxNode) -> Option<ast::BlockExpr> {
    let statement = ast::ExprStmt::cast(previous.clone())?;
    let ast::Expr::IfExpr(branch) = statement.expr()? else {
        return None;
    };
    branch
        .else_token()
        .is_none()
        .then(|| branch.then_branch())
        .flatten()
}

fn preceding_guard(previous: &ra_ap_syntax::SyntaxNode) -> bool {
    preceding_if_body(previous)
        .and_then(|block| outcome(&block))
        .is_some_and(|outcome| matches!(outcome, Branch::Return { .. }))
}

fn preceding_exit_guard(previous: &ra_ap_syntax::SyntaxNode) -> bool {
    preceding_if_body(previous)
        .and_then(|body| single_expression(&body))
        .is_some_and(
            |expression| matches!(expression, ast::Expr::ReturnExpr(exit) if exit.expr().is_some()),
        )
}

fn wrapped_boolean(expr: ast::Expr) -> Option<(Option<TextRange>, bool)> {
    if let Some(value) = boolean(expr.clone()) {
        return Some((None, value));
    }
    let ast::Expr::CallExpr(call) = super::without_parens(expr)? else {
        return None;
    };
    let mut args = call.arg_list()?.args();
    let value = boolean(args.next()?)?;
    if args.next().is_some() {
        return None;
    }
    Some((Some(call.syntax().text_range()), value))
}

fn guard_range(branch: &ast::IfExpr, branch_value: Branch) -> Option<TextRange> {
    let Branch::Return { value, constructor } = branch_value else {
        return None;
    };
    if constructor.is_some() {
        return None;
    }
    let statement = ast::ExprStmt::cast(branch.syntax().parent()?)?;
    let list = ast::StmtList::cast(statement.syntax().parent()?)?;
    let tail = list.tail_expr()?;
    if statement.syntax().next_sibling().as_ref() != Some(tail.syntax())
        || statement
            .syntax()
            .prev_sibling()
            .as_ref()
            .is_some_and(preceding_guard)
        || {
            let (tail_constructor, tail_value) = wrapped_boolean(tail.clone())?;
            tail_constructor.is_some() || tail_value == value
        }
    {
        return None;
    }
    let end = tail.syntax().text_range().end();
    let range = TextRange::new(branch.if_token()?.text_range().start(), end);
    (!span_has_comment(branch.syntax(), range)).then_some(range)
}

pub struct WrappedGuard {
    pub range: TextRange,
    first: TextRange,
    second: TextRange,
}

impl WrappedGuard {
    #[must_use]
    pub fn lower(branch: &ast::IfExpr) -> Option<Self> {
        if branch.else_branch().is_some() || super::binds_pattern(branch) {
            return None;
        }
        let Branch::Return {
            value: first_value,
            constructor: Some(first),
        } = outcome(&branch.then_branch()?)?
        else {
            return None;
        };
        let statement = ast::ExprStmt::cast(branch.syntax().parent()?)?;
        let list = ast::StmtList::cast(statement.syntax().parent()?)?;
        let tail = list.tail_expr()?;
        if statement.syntax().next_sibling().as_ref() != Some(tail.syntax())
            || statement
                .syntax()
                .prev_sibling()
                .as_ref()
                .is_some_and(preceding_exit_guard)
        {
            return None;
        }
        let (Some(second), second_value) = wrapped_boolean(tail.clone())? else {
            return None;
        };
        if first_value == second_value {
            return None;
        }
        let range = TextRange::new(
            branch.if_token()?.text_range().start(),
            tail.syntax().text_range().end(),
        );
        (!span_has_comment(branch.syntax(), range)).then_some(Self {
            range,
            first,
            second,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Ask {
        Ask {
            span: span(self.first),
            want: Want::SameBooleanConstructor(span(self.second)),
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !matches!(
            facts.answer(
                span(self.first),
                Want::SameBooleanConstructor(span(self.second))
            ),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this `if` guard returns a bool literal and is followed by another",
        })
    }
}

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

#[must_use]
pub fn check(branch: &ast::IfExpr) -> Option<Candidate> {
    let then = outcome(&branch.then_branch()?)?;
    if super::binds_pattern(branch) {
        return None;
    }
    let (range, message) = match branch.else_branch() {
        Some(ast::ElseBranch::Block(block)) => {
            let (a, b) = match (then, outcome(&block)?) {
                (Branch::Value(a), Branch::Value(b)) => (a, b),
                (
                    Branch::Return {
                        value: a,
                        constructor: None,
                    },
                    Branch::Return {
                        value: b,
                        constructor: None,
                    },
                ) => (a, b),
                _ => return None,
            };
            let message = match (a, b) {
                (true, true) => "this if-then-else expression will always return true",
                (false, false) => "this if-then-else expression will always return false",
                _ => "this if-then-else expression returns a bool literal",
            };
            (
                TextRange::new(
                    branch.if_token()?.text_range().start(),
                    branch.syntax().text_range().end(),
                ),
                message,
            )
        },
        None if branch.else_token().is_none() => (
            guard_range(branch, then)?,
            "this `if` guard returns a bool literal and is followed by another",
        ),
        _ => return None,
    };
    Some(Candidate {
        lint: &LINT,
        range,
        message,
    })
}

#[cfg(test)]
#[path = "tests/needless_bool.rs"]
mod tests;

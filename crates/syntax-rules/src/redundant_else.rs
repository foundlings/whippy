//! Written else blocks preceded by branches with explicit exits.
use ra_ap_syntax::ast::HasName as _;
use ra_ap_syntax::{AstNode, SyntaxKind, TextRange, ast, ast::ArithOp};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_else",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(initial: &ast::IfExpr) -> Option<Candidate> {
    let (then, other) = site(initial)?;
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(
            then.syntax().text_range().end(),
            other.syntax().text_range().end(),
        ),
        message: "redundant else block",
    })
}

/// An else chain whose earlier branches need type evidence to prove divergence.
pub struct Typed {
    pub range: TextRange,
    asks: Vec<Ask>,
}

impl Typed {
    /// Lower a written if chain with direct branches that may diverge by type.
    #[must_use]
    pub fn lower(initial: &ast::IfExpr) -> Option<Self> {
        if check(initial).is_some() {
            return None;
        }
        let parent = initial.syntax().parent()?;
        if !ast::ExprStmt::can_cast(parent.kind())
            && !ast::StmtList::can_cast(parent.kind())
        {
            return None;
        }

        let mut branch = initial.clone();
        let mut asks = Vec::new();
        loop {
            if branch
                .condition()?
                .syntax()
                .descendants()
                .any(|part| ast::LetExpr::can_cast(part.kind()))
            {
                return None;
            }
            let then = branch.then_branch()?;
            if !exits(&then) {
                let expression = terminal_expression(&then)?;
                let range = typed_expression_range(&expression)?;
                asks.push(Ask {
                    span: Span {
                        start: range.start().into(),
                        end: range.end().into(),
                    },
                    want: Want::DivergingCall,
                });
            }
            match branch.else_branch()? {
                ast::ElseBranch::IfExpr(next) => branch = next,
                ast::ElseBranch::Block(other) => {
                    if asks.is_empty() {
                        return None;
                    }
                    return Some(Self {
                        range: TextRange::new(
                            then.syntax().text_range().end(),
                            other.syntax().text_range().end(),
                        ),
                        asks,
                    });
                },
            }
        }
    }

    /// Return one divergence query for each type-dependent branch expression.
    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.asks.iter().copied()
    }

    /// Report only when every queried branch has positive divergence evidence.
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.asks
            .iter()
            .all(|ask| {
                matches!(facts.answer(ask.span, ask.want), Some(Answer::Holds(true)))
            })
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "redundant else block",
            })
    }
}

fn terminal_expression(block: &ast::BlockExpr) -> Option<ast::Expr> {
    if block.label().is_some()
        || block.async_token().is_some()
        || block.const_token().is_some()
        || block.gen_token().is_some()
        || block.move_token().is_some()
        || block.unsafe_token().is_some()
        || block.try_block_modifier().is_some()
    {
        return None;
    }
    let body = block.stmt_list()?;
    body.tail_expr().or_else(|| {
        let ast::Stmt::ExprStmt(statement) = body.statements().last()? else {
            return None;
        };
        statement.expr()
    })
}

fn typed_expression_range(expression: &ast::Expr) -> Option<TextRange> {
    match expression {
        ast::Expr::PrefixExpr(prefix)
            if matches!(prefix.op_kind(), Some(ast::UnaryOp::Deref | ast::UnaryOp::Not)) =>
        {
            Some(expression.syntax().text_range())
        },
        ast::Expr::BinExpr(binary)
            if binary.op_kind() == Some(ast::BinaryOp::ArithOp(ArithOp::Add)) =>
        {
            Some(expression.syntax().text_range())
        },
        ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_) => {
            Some(expression.syntax().text_range())
        },
        _ => None,
    }
}

/// A small edit for a one-line else block containing one ordinary statement.
pub struct Edit {
    pub range: TextRange,
    pub replacement: String,
}

/// Return a machine-safe replacement for a simple else statement.
#[must_use]
pub fn simple_statement_edit(initial: &ast::IfExpr) -> Option<Edit> {
    let (then, other) = site(initial)?;
    let body = other.stmt_list()?;
    let mut token = then.syntax().last_token()?.next_token()?;
    while token.text_range().start() < other.syntax().text_range().start() {
        if token.kind() == SyntaxKind::COMMENT {
            return None;
        }
        token = token.next_token()?;
    }
    if body.tail_expr().is_some()
        || other.syntax().text().to_string().contains('\n')
        || other.syntax().descendants_with_tokens().any(|element| {
            element
                .as_token()
                .is_some_and(|token| token.kind() == SyntaxKind::COMMENT)
        })
    {
        return None;
    }
    let mut statements = body.statements();
    let ast::Stmt::ExprStmt(statement) = statements.next()? else {
        return None;
    };
    if statements.next().is_some() {
        return None;
    }
    statement.semicolon_token()?;
    if statement
        .syntax()
        .children()
        .any(|child| child.kind() == SyntaxKind::ATTR)
    {
        return None;
    }
    Some(Edit {
        range: TextRange::new(
            then.syntax().text_range().end(),
            other.syntax().text_range().end(),
        ),
        replacement: format!("{}{}", indentation(initial), statement.syntax().text()),
    })
}

fn indentation(initial: &ast::IfExpr) -> String {
    let mut previous = initial
        .syntax()
        .first_token()
        .and_then(|token| token.prev_token());
    while let Some(token) = previous {
        if let Some((_, line)) = token.text().rsplit_once('\n') {
            return line.chars().take_while(|c| c.is_whitespace()).collect();
        }
        previous = token.prev_token();
    }
    String::new()
}

fn site(initial: &ast::IfExpr) -> Option<(ast::BlockExpr, ast::BlockExpr)> {
    let parent = initial.syntax().parent()?;
    if !ast::ExprStmt::can_cast(parent.kind()) && !ast::StmtList::can_cast(parent.kind()) {
        return None;
    }

    let mut branch = initial.clone();
    loop {
        if branch
            .condition()?
            .syntax()
            .descendants()
            .any(|part| ast::LetExpr::can_cast(part.kind()))
        {
            return None;
        }
        let then = branch.then_branch()?;
        if !exits(&then) {
            return None;
        }
        match branch.else_branch()? {
            ast::ElseBranch::IfExpr(next) => branch = next,
            ast::ElseBranch::Block(other) => {
                return Some((then, other));
            },
        }
    }
}

fn exits(block: &ast::BlockExpr) -> bool {
    if block.label().is_some()
        || block.async_token().is_some()
        || block.const_token().is_some()
        || block.gen_token().is_some()
        || block.move_token().is_some()
        || block.unsafe_token().is_some()
        || block.try_block_modifier().is_some()
    {
        return false;
    }
    let Some(body) = block.stmt_list() else {
        return false;
    };
    let last = body.tail_expr().or_else(|| {
        let ast::Stmt::ExprStmt(statement) = body.statements().last()? else {
            return None;
        };
        statement.expr()
    });
    last.is_some_and(expression_exits)
}

fn expression_exits(expression: ast::Expr) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only explicit written control flow and panic shapes prove divergence"
    )]
    match expression {
        ast::Expr::ReturnExpr(_) | ast::Expr::BreakExpr(_) | ast::Expr::ContinueExpr(_) => true,
        ast::Expr::BlockExpr(block) => exits(&block),
        ast::Expr::MacroExpr(expression) => written_panic(&expression),
        ast::Expr::MatchExpr(expression) => {
            let Some(arms) = expression.match_arm_list() else {
                return false;
            };
            let arms: Vec<_> = arms.arms().collect();
            !arms.is_empty()
                && arms.iter().all(|arm| {
                    arm.guard().is_none() && arm.expr().is_some_and(|body| expression_exits(body))
                })
        },
        ast::Expr::IfExpr(expression) => {
            let Some(then) = expression.then_branch() else {
                return false;
            };
            let Some(other) = expression.else_branch() else {
                return false;
            };
            exits(&then)
                && match other {
                    ast::ElseBranch::Block(block) => exits(&block),
                    ast::ElseBranch::IfExpr(branch) => expression_exits(ast::Expr::IfExpr(branch)),
                }
        },
        _ => false,
    }
}

fn written_panic(expression: &ast::MacroExpr) -> bool {
    let Some(call) = expression.macro_call() else {
        return false;
    };
    let Some(path) = call.path() else {
        return false;
    };
    let syntax = path.syntax();
    let written = [
        &["panic"][..],
        &["std", "::", "panic"][..],
        &["core", "::", "panic"][..],
        &["::", "std", "::", "panic"][..],
        &["::", "core", "::", "panic"][..],
    ]
    .iter()
    .any(|parts| crate::spelling(syntax, parts));
    if !written {
        return false;
    }
    let Some(root) = expression.syntax().ancestors().last() else {
        return false;
    };
    !root
        .descendants()
        .filter_map(ast::MacroRules::cast)
        .any(|definition| {
            definition.name().is_some_and(|name| name.text() == "panic")
                && definition.syntax().text_range().start()
                    < expression.syntax().text_range().start()
                && macro_scope_contains(&definition, expression.syntax())
        })
}

fn macro_scope_contains(definition: &ast::MacroRules, use_site: &ra_ap_syntax::SyntaxNode) -> bool {
    let scope = definition.syntax().ancestors().find(|ancestor| {
        ast::BlockExpr::can_cast(ancestor.kind())
            || ast::Fn::can_cast(ancestor.kind())
            || ast::Module::can_cast(ancestor.kind())
            || ancestor.kind() == SyntaxKind::SOURCE_FILE
    });
    scope.is_some_and(|scope| use_site.ancestors().any(|ancestor| ancestor == scope))
}

#[cfg(test)]
#[path = "tests/redundant_else.rs"]
mod tests;

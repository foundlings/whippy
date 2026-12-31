//! Recognize boolean branches and direct guards followed by a boolean tail.
use ra_ap_syntax::{AstNode, SyntaxKind, TextRange, ast, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_bool",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[derive(Clone)]
enum Branch {
    Value(bool),
    Return { value: bool, constructor: Option<String> },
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
    node.ancestors()
        .last()
        .is_some_and(|root| {
            root.descendants_with_tokens().any(|element| {
                element.kind() == SyntaxKind::COMMENT
                    && element.text_range().intersect(range).is_some()
            })
        })
}

fn outcome(block: &ast::BlockExpr) -> Option<Branch> {
    let list = block.stmt_list()?;
    list.r_curly_token()?;
    let mut statements = list.statements();
    let expression = match (list.tail_expr(), statements.next()) {
        (Some(tail), None) => super::without_parens(tail)?,
        (None, Some(ast::Stmt::ExprStmt(statement))) if statements.next().is_none() => {
            let expr @ ast::Expr::ReturnExpr(_) = statement.expr()? else {
                return None;
            };
            expr
        },
        _ => return None,
    };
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

fn preceding_guard(previous: &ra_ap_syntax::SyntaxNode) -> bool {
    let Some(statement) = ast::ExprStmt::cast(previous.clone()) else {
        return false;
    };
    let Some(ast::Expr::IfExpr(branch)) = statement.expr() else {
        return false;
    };
    branch.else_token().is_none()
        && branch
            .then_branch()
            .and_then(|block| outcome(&block))
            .is_some_and(|outcome| matches!(outcome, Branch::Return { .. }))
}

fn constructor_name(expr: &ast::Expr) -> Option<String> {
    let ast::Expr::CallExpr(call) = super::without_parens(expr.clone())? else {
        return None;
    };
    if call.arg_list()?.args().count() != 1 {
        return None;
    }
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    let path = path.path()?;
    let text = path.syntax().text().to_string();
    let last = path.segment()?.name_ref()?.text().to_string();
    let root = path.syntax().ancestors().last()?;
    if root.descendants().filter_map(ast::Fn::cast).any(|function| {
        function.name().is_some_and(|name| name.text() == last)
    }) {
        return None;
    }
    if matches!(text.as_str(), "Some" | "std::option::Option::Some" | "core::option::Option::Some") {
        return Some("option::Some".to_owned());
    }
    if matches!(text.as_str(), "Ok" | "std::result::Result::Ok" | "core::result::Result::Ok") {
        return Some("result::Ok".to_owned());
    }
    if text == last
        && root.descendants().filter_map(ast::Struct::cast).any(|structure| {
                structure.name().is_some_and(|name| name.text() == last)
                    && structure.syntax().children().any(|child| {
                        ast::TupleFieldList::can_cast(child.kind())
                    })
            })
    {
        return Some(text);
    }
    None
}

fn wrapped_boolean(expr: ast::Expr) -> Option<(Option<String>, bool)> {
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
    let constructor = constructor_name(&ast::Expr::CallExpr(call))?;
    Some((Some(constructor), value))
}

fn guard_range(branch: &ast::IfExpr, branch_value: Branch) -> Option<TextRange> {
    let Branch::Return { value, constructor } = branch_value else {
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
            .is_some_and(preceding_guard)
        || {
            let (tail_constructor, tail_value) = wrapped_boolean(tail.clone())?;
            tail_constructor != constructor || tail_value == value
        }
    {
        return None;
    }
    let end = tail.syntax().text_range().end();
    let range = TextRange::new(branch.if_token()?.text_range().start(), end);
    (!span_has_comment(branch.syntax(), range)).then_some(range)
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
                (Branch::Value(a), Branch::Value(b)) => {
                    (a, b)
                },
                (Branch::Return { value: a, constructor: left }, Branch::Return { value: b, constructor: right }) if left == right => (a, b),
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

//! An `if` whose whole body is another `if` can join both conditions.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::collapsible_if",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

/// A comment before the sole expression can describe the nested condition.
fn only_if(block: &ast::BlockExpr) -> Option<ast::IfExpr> {
    let list = block.stmt_list()?;
    let leading_comment = list
        .syntax()
        .children_with_tokens()
        .take_while(|element| element.as_token().is_some())
        .any(|element| element.kind() == SyntaxKind::COMMENT);
    if leading_comment {
        return None;
    }
    let mut statements = list.statements();
    let mut expression = match (statements.next(), statements.next(), list.tail_expr()) {
        (None, _, Some(tail)) => tail,
        (Some(ast::Stmt::ExprStmt(statement)), None, None) => statement.expr()?,
        _ => return None,
    };
    loop {
        if expression
            .syntax()
            .children()
            .any(|child| child.kind() == SyntaxKind::ATTR)
        {
            return None;
        }
        if let ast::Expr::IfExpr(inner) = expression {
            return inner.else_branch().is_none().then_some(inner);
        }
        let ast::Expr::ParenExpr(group) = expression else {
            return None;
        };
        expression = group.expr()?;
    }
}

/// A source range and replacement in a machine-applicable suggestion.
pub struct Edit {
    pub range: TextRange,
    pub replacement: String,
}

/// Machine-applicable edits for a plain nested condition.
#[must_use]
pub fn machine_edits(node: &SyntaxNode) -> Option<Vec<Edit>> {
    let outer = ast::IfExpr::cast(node.clone())?;
    if outer.else_branch().is_some() {
        return None;
    }
    let outer_block = outer.then_branch()?;
    if outer_block.label().is_some() {
        return None;
    }
    let inner = only_if(&outer_block)?;
    if inner
        .syntax()
        .parent()
        .is_some_and(|parent| parent.kind() == SyntaxKind::PAREN_EXPR)
    {
        return None;
    }
    let inner_block = inner.then_branch()?;
    if inner_block.label().is_some() {
        return None;
    }
    let binds = |condition: Option<ast::Expr>| {
        condition.is_some_and(|condition| {
            condition
                .syntax()
                .descendants()
                .any(|inside| ast::LetExpr::can_cast(inside.kind()))
        })
    };
    if binds(outer.condition()) || binds(inner.condition()) {
        return None;
    }
    let outer_condition = outer.condition()?;
    let inner_condition = inner.condition()?;
    if has_comment_outside_inner(&outer_block, &inner) {
        return None;
    }
    let outer_statements = outer_block.stmt_list()?;
    let open_token = outer_statements.l_curly_token()?;
    let close_token = outer_statements.r_curly_token()?;
    let inner_token = inner.if_token()?;
    let open = with_leading_whitespace(&open_token);
    let close = with_leading_whitespace(&close_token);
    let inner_if = inner_token.text_range();
    let has_line_break = open_token
        .next_token()
        .is_some_and(|token| token.kind() == SyntaxKind::WHITESPACE && token.text().contains('\n'));
    if !has_line_break {
        return None;
    }
    let mut edits = vec![
        Edit {
            range: open,
            replacement: String::new(),
        },
        Edit {
            range: close,
            replacement: String::new(),
        },
        Edit {
            range: inner_if,
            replacement: "&&".to_owned(),
        },
    ];
    parenthesize_or(&outer_condition, &mut edits);
    parenthesize_or(&inner_condition, &mut edits);
    Some(edits)
}

fn with_leading_whitespace(token: &ra_ap_syntax::SyntaxToken) -> TextRange {
    token
        .prev_token()
        .filter(|previous| previous.kind() == SyntaxKind::WHITESPACE)
        .map_or_else(
            || token.text_range(),
            |previous| TextRange::new(previous.text_range().start(), token.text_range().end()),
        )
}

fn has_comment_outside_inner(block: &ast::BlockExpr, inner: &ast::IfExpr) -> bool {
    let inner_range = inner.syntax().text_range();
    block.syntax().descendants_with_tokens().any(|element| {
        element.as_token().is_some_and(|token| {
            token.kind() == SyntaxKind::COMMENT
                && (token.text_range().end() <= inner_range.start()
                    || token.text_range().start() >= inner_range.end())
        })
    })
}

fn parenthesize_or(condition: &ast::Expr, edits: &mut Vec<Edit>) {
    if matches!(condition, ast::Expr::BinExpr(binary)
        if binary.op_kind() == Some(ast::BinaryOp::LogicOp(ast::LogicOp::Or)))
    {
        let range = condition.syntax().text_range();
        edits.push(Edit {
            range: TextRange::empty(range.start()),
            replacement: "(".to_owned(),
        });
        edits.push(Edit {
            range: TextRange::empty(range.end()),
            replacement: ")".to_owned(),
        });
    }
}

pub fn check(node: &SyntaxNode, chains: bool) -> Option<Candidate> {
    let outer = ast::IfExpr::cast(node.clone())?;
    if outer.else_branch().is_some() {
        return None;
    }
    let inner = only_if(&outer.then_branch()?)?;
    let binds = |condition: Option<ast::Expr>| {
        condition.is_some_and(|condition| {
            condition
                .syntax()
                .descendants()
                .any(|inside| ast::LetExpr::can_cast(inside.kind()))
        })
    };
    if !chains && (binds(outer.condition()) || binds(inner.condition())) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "this `if` statement can be collapsed",
    })
}

#[cfg(test)]
#[path = "tests/collapsible_if.rs"]
mod tests;

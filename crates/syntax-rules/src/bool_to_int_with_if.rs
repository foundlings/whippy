//! Direct literal one and zero results encode a boolean as an integer.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::bool_to_int_with_if",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[derive(PartialEq, Eq)]
enum Bit {
    Zero,
    One,
}

fn only_tail(block: &ast::BlockExpr) -> Option<ast::Expr> {
    let list = block.stmt_list()?;
    list.r_curly_token()?;
    if list.statements().next().is_some()
        || list.syntax().children_with_tokens().any(|element| {
            matches!(
                element.kind(),
                SyntaxKind::SEMICOLON | SyntaxKind::ERROR | SyntaxKind::ATTR
            )
        })
    {
        return None;
    }
    list.tail_expr()
}

fn bit(block: &ast::BlockExpr) -> Option<Bit> {
    let ast::Expr::Literal(literal) = super::without_parens(only_tail(block)?)? else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    let (_, digits, suffix) = number.split_into_parts();
    if !matches!(
        suffix,
        "" | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
    ) {
        return None;
    }
    let mut digits = digits.bytes().filter(|digit| *digit != b'_').peekable();
    digits.peek()?;
    match digits.find(|digit| *digit != b'0') {
        None => Some(Bit::Zero),
        Some(b'1') if digits.next().is_none() => Some(Bit::One),
        Some(_) => None,
    }
}

fn in_constant_context(node: &SyntaxNode) -> bool {
    for parent in node.ancestors().skip(1) {
        if matches!(
            parent.kind(),
            SyntaxKind::CONST
                | SyntaxKind::STATIC
                | SyntaxKind::CONST_ARG
                | SyntaxKind::ARRAY_TYPE
                | SyntaxKind::VARIANT
        ) || ast::BlockExpr::cast(parent.clone())
            .is_some_and(|block| block.const_token().is_some())
        {
            return true;
        }
        if let Some(function) = ast::Fn::cast(parent.clone()) {
            return function.const_token().is_some();
        }
        if let Some(closure) = ast::ClosureExpr::cast(parent.clone()) {
            return closure.const_token().is_some();
        }
        if let Some(array) = ast::ArrayExpr::cast(parent)
            && let ast::ArrayExprKind::Repeat {
                repeat: Some(count),
                ..
            } = array.kind()
            && count
                .syntax()
                .text_range()
                .contains_range(node.text_range())
        {
            return true;
        }
    }
    false
}

#[must_use]
pub fn check(branch: &ast::IfExpr) -> Option<Candidate> {
    let ast::ElseBranch::Block(alternative) = branch.else_branch()? else {
        return None;
    };
    if bit(&branch.then_branch()?)? == bit(&alternative)?
        || super::binds_pattern(branch)
        || in_constant_context(branch.syntax())
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(
            branch.if_token()?.text_range().start(),
            branch.syntax().text_range().end(),
        ),
        message: "boolean to int conversion using if",
    })
}

#[cfg(test)]
#[path = "tests/bool_to_int_with_if.rs"]
mod tests;

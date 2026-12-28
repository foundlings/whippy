//! Directly written assignment shapes and side-effect-free place comparisons.
use crate::{range_literals::magnitude, tail_position::unparenthesized};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasAttrs};

pub(crate) struct Assignment {
    pub(crate) target: ast::Expr,
    pub(crate) value: ast::Expr,
    pub(crate) operator: Option<ast::ArithOp>,
    pub(crate) range: TextRange,
}

impl Assignment {
    pub(crate) fn lower(node: &SyntaxNode) -> Option<Self> {
        let expression = ast::BinExpr::cast(node.clone())?;
        let ast::BinaryOp::Assignment { op } = expression.op_kind()? else {
            return None;
        };
        Some(Self {
            target: unparenthesized(expression.lhs()?)?,
            value: unparenthesized(expression.rhs()?)?,
            operator: op,
            range: node.text_range(),
        })
    }

    pub(crate) fn statement(statement: &ast::Stmt) -> Option<Self> {
        let ast::Stmt::ExprStmt(statement) = statement else {
            return None;
        };
        statement.semicolon_token()?;
        let expr = unparenthesized(statement.expr()?)?;
        if expr.attrs().next().is_some() {
            return None;
        }
        Self::lower(expr.syntax())
    }

    pub(crate) fn plain(&self) -> bool {
        self.operator.is_none()
    }
}

pub(crate) fn local_name(expression: &ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = expression else {
        return None;
    };
    let path = path.path()?;
    if path.qualifier().is_some() || path.coloncolon_token().is_some() {
        return None;
    }
    let name = path.segment()?.name_ref()?;
    let text = name.text();
    Some(text.strip_prefix("r#").unwrap_or(text).to_owned())
}

pub(crate) fn same_place(left: &ast::Expr, right: &ast::Expr) -> bool {
    let (Some(left), Some(right)) = (
        unparenthesized(left.clone()),
        unparenthesized(right.clone()),
    ) else {
        return false;
    };
    match (&left, &right) {
        (ast::Expr::PathExpr(_), ast::Expr::PathExpr(_)) => local_name(&left)
            .is_some_and(|name| local_name(&right).is_some_and(|other| name == other)),
        (ast::Expr::FieldExpr(left), ast::Expr::FieldExpr(right)) => {
            left.name_ref()
                .zip(right.name_ref())
                .is_some_and(|(l, r)| l.text() == r.text())
                && left
                    .expr()
                    .zip(right.expr())
                    .is_some_and(|(l, r)| same_place(&l, &r))
        },
        (ast::Expr::PrefixExpr(left), ast::Expr::PrefixExpr(right))
            if left.op_kind() == Some(ast::UnaryOp::Deref)
                && right.op_kind() == Some(ast::UnaryOp::Deref) =>
        {
            left.expr()
                .zip(right.expr())
                .is_some_and(|(l, r)| same_place(&l, &r))
        },
        (ast::Expr::IndexExpr(left), ast::Expr::IndexExpr(right)) => {
            left.base()
                .zip(right.base())
                .is_some_and(|(l, r)| same_place(&l, &r))
                && left
                    .index()
                    .zip(right.index())
                    .is_some_and(|(l, r)| same_index(&l, &r))
        },
        _ => false,
    }
}

fn same_index(left: &ast::Expr, right: &ast::Expr) -> bool {
    let (Some(left), Some(right)) = (
        unparenthesized(left.clone()),
        unparenthesized(right.clone()),
    ) else {
        return false;
    };
    if let (Some(left), Some(right)) = (index_number(&left), index_number(&right)) {
        return left == right;
    }
    match (&left, &right) {
        (ast::Expr::BinExpr(left), ast::Expr::BinExpr(right))
            if matches!(left.op_kind(), Some(ast::BinaryOp::ArithOp(_)))
                && left.op_kind() == right.op_kind() =>
        {
            left.lhs()
                .zip(right.lhs())
                .is_some_and(|(l, r)| same_index(&l, &r))
                && left
                    .rhs()
                    .zip(right.rhs())
                    .is_some_and(|(l, r)| same_index(&l, &r))
        },
        _ => same_place(&left, &right),
    }
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Only written integer literals and checked arithmetic are evidence"
)]
pub(crate) fn index_number(expression: &ast::Expr) -> Option<u32> {
    let expr = unparenthesized(expression.clone())?;
    match expr {
        ast::Expr::Literal(literal) => {
            let ast::LiteralKind::IntNumber(number) = literal.kind() else {
                return None;
            };
            let (_, _, suffix) = number.split_into_parts();
            if !suffix.is_empty() && suffix != "usize" {
                return None;
            }
            u32::try_from(magnitude(&number)?).ok()
        },
        ast::Expr::BinExpr(binary) => {
            let left = index_number(&binary.lhs()?)?;
            let right = index_number(&binary.rhs()?)?;
            match binary.op_kind()? {
                ast::BinaryOp::ArithOp(ast::ArithOp::Add) => left.checked_add(right),
                ast::BinaryOp::ArithOp(ast::ArithOp::Sub) => left.checked_sub(right),
                ast::BinaryOp::ArithOp(ast::ArithOp::Mul) => left.checked_mul(right),
                ast::BinaryOp::ArithOp(ast::ArithOp::Div) => left.checked_div(right),
                ast::BinaryOp::ArithOp(ast::ArithOp::Rem) => left.checked_rem(right),
                _ => None,
            }
        },
        _ => None,
    }
}

pub(crate) fn mentions_local(expression: &ast::Expr, name: &str) -> bool {
    expression
        .syntax()
        .descendants()
        .filter_map(ast::Expr::cast)
        .any(|child| local_name(&child).is_some_and(|path| path == name))
}

pub(crate) fn commutative(operator: ast::ArithOp) -> bool {
    matches!(
        operator,
        ast::ArithOp::Add
            | ast::ArithOp::Mul
            | ast::ArithOp::BitAnd
            | ast::ArithOp::BitOr
            | ast::ArithOp::BitXor
    )
}

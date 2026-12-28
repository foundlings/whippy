//! Syntax and primitive type evidence shared by guarded integer assignments.
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, BinaryOp, CmpOp, Expr},
};
use whippy_evidence::{Ask, Facts, Want};

use crate::operator_site::{reverse, same_place};
use crate::operator_value::{IntegerType, Value, read_type, strip, tail};

pub(crate) struct Guard {
    pub relation: CmpOp,
    pub bound: Value,
    target: TextRange,
    left: TextRange,
    right: TextRange,
}

impl Guard {
    pub fn lower(condition: Expr, target: &Expr) -> Option<Self> {
        let (op, left, right) = comparison(condition)?;
        let (target_side, bound, relation) = if same_place(target, &left) {
            (left, right, op)
        } else if same_place(target, &right) {
            (right, left, reverse(op))
        } else {
            return None;
        };
        Some(Self {
            relation,
            bound: Value::local(&bound)?,
            target: target.syntax().text_range(),
            left: target_side.syntax().text_range(),
            right: bound.syntax().text_range(),
        })
    }

    pub fn asks(&self) -> Vec<Ask> {
        let mut questions = vec![
            crate::ask(self.target, Want::Type),
            crate::ask(self.left, Want::Type),
            crate::ask(self.right, Want::Type),
        ];
        self.bound.asks(&mut questions);
        questions
    }

    pub fn integer(&self, facts: &Facts) -> Option<IntegerType> {
        let ty = read_type(facts, self.target)?;
        if read_type(facts, self.left)? != ty || read_type(facts, self.right)? != ty {
            return None;
        }
        IntegerType::from_type(ty)
    }
}

pub(crate) fn comparison(condition: Expr) -> Option<(CmpOp, Expr, Expr)> {
    let Expr::BinExpr(condition) = strip(condition)? else {
        return None;
    };
    let BinaryOp::CmpOp(op) = condition.op_kind()? else {
        return None;
    };
    Some((op, strip(condition.lhs()?)?, strip(condition.rhs()?)?))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Body {
    Statement,
    Tail,
}

pub(crate) fn only_expr(block: &ast::BlockExpr) -> Option<(Expr, Body)> {
    if block.modifier().is_some() {
        return None;
    }
    let list = block.stmt_list()?;
    list.r_curly_token()?;
    let mut statements = list.statements();
    let Some(statement) = statements.next() else {
        return Some((list.tail_expr()?, Body::Tail));
    };
    let ast::Stmt::ExprStmt(statement) = statement else {
        return None;
    };
    if statements.next().is_some() || list.tail_expr().is_some() {
        return None;
    }
    Some((statement.expr()?, Body::Statement))
}

pub(crate) fn peel_tails(mut expr: Expr) -> Option<Expr> {
    loop {
        let Expr::BlockExpr(block) = strip(expr)? else {
            return None;
        };
        if block.modifier().is_some() {
            return None;
        }
        let inner = strip(tail(&block)?)?;
        if !matches!(inner, Expr::BlockExpr(_)) {
            return Some(inner);
        }
        expr = inner;
    }
}

pub(crate) fn in_constant_context(node: &SyntaxNode) -> bool {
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
        if let Some(closure) = ast::ClosureExpr::cast(parent) {
            return closure.const_token().is_some();
        }
    }
    false
}

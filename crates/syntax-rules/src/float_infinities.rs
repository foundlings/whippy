//! Select only repeated local paths and visibly opposite infinities for resolution.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::{Ask, Want};

use crate::range_context::ask;

#[derive(Clone, Copy)]
pub(crate) enum Classification {
    Finite,
    Infinite,
}

pub(crate) fn question(node: &SyntaxNode, classification: Classification) -> Option<Ask> {
    let (logic, negated) = match classification {
        Classification::Finite => (ast::LogicOp::And, true),
        Classification::Infinite => (ast::LogicOp::Or, false),
    };
    let binary = ast::BinExpr::cast(node.clone())?;
    if binary.op_kind()? != ast::BinaryOp::LogicOp(logic) {
        return None;
    }
    let (first, left) = comparison(binary.lhs()?, negated)?;
    let (second, right) = comparison(binary.rhs()?, negated)?;
    if first.text() != second.text() || left == right {
        return None;
    }
    if crate::assignment_sequence::const_context(node) && !crate::msrv::supports_at(node, (1, 83)) {
        return None;
    }
    Some(ask(node.text_range(), Want::LocalFloatInfinities))
}

#[derive(PartialEq, Eq)]
enum Infinity {
    Positive,
    Negative,
}

fn comparison(value: ast::Expr, negated: bool) -> Option<(ast::NameRef, Infinity)> {
    let ast::Expr::BinExpr(test) = value else {
        return None;
    };
    if test.op_kind()? != ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated }) {
        return None;
    }
    let (ast::Expr::PathExpr(a), ast::Expr::PathExpr(b)) = (test.lhs()?, test.rhs()?) else {
        return None;
    };
    let (local, constant) = match (a.path()?, b.path()?) {
        (a, b) if a.qualifier().is_none() && b.qualifier().is_some() => (a, b),
        (a, b) if b.qualifier().is_none() && a.qualifier().is_some() => (b, a),
        _ => return None,
    };
    let kind = match constant.segment()?.name_ref()?.text() {
        "INFINITY" => Infinity::Positive,
        "NEG_INFINITY" => Infinity::Negative,
        _ => return None,
    };
    Some((local.segment()?.name_ref()?, kind))
}

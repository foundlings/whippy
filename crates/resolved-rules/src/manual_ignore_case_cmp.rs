use crate::string_sites::{fact, range, Site};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, BinaryOp, CmpOp},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_ignore_case_cmp",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(node: &SyntaxNode) -> Option<Site> {
    let binary = ast::BinExpr::cast(node.clone())?;
    if !matches!(binary.op_kind()?, BinaryOp::CmpOp(CmpOp::Eq { .. })) {
        return None;
    }
    let left = operand(binary.lhs()?)?;
    let right = operand(binary.rhs()?)?;
    let conversion_fact = |call: &ast::MethodCallExpr| fact(call, StringFact::StringOrStrMethod);
    let requirements = match (left, right) {
        (
            Operand::Conversion(left, left_direction),
            Operand::Conversion(right, right_direction),
        ) => {
            if left_direction != right_direction {
                return None;
            }
            vec![conversion_fact(&left), conversion_fact(&right)]
        },
        (Operand::Conversion(call, _), Operand::Literal)
        | (Operand::Literal, Operand::Conversion(call, _)) => {
            if call
                .receiver()?
                .syntax()
                .descendants()
                .any(|node| ast::MacroExpr::can_cast(node.kind()))
            {
                return None;
            }
            vec![conversion_fact(&call)]
        },
        (Operand::Literal, Operand::Literal) => return None,
    };
    Some(Site::new(
        &LINT,
        range(&binary),
        "manual case-insensitive ASCII comparison",
        requirements,
    ))
}

#[derive(PartialEq, Eq)]
enum Direction {
    Lower,
    Upper,
}

enum Operand {
    Conversion(ast::MethodCallExpr, Direction),
    Literal,
}

fn operand(expr: ast::Expr) -> Option<Operand> {
    if let ast::Expr::MethodCallExpr(call) = expr {
        let direction = match call.name_ref()?.text() {
            "to_ascii_lowercase" => Direction::Lower,
            "to_ascii_uppercase" => Direction::Upper,
            _ => return None,
        };
        return Some(Operand::Conversion(call, direction));
    }
    let ast::Expr::Literal(literal) = expr else {
        return None;
    };
    matches!(literal.kind(), ast::LiteralKind::String(_)).then_some(Operand::Literal)
}

#[cfg(test)]
#[path = "tests/manual_ignore_case_cmp.rs"]
mod tests;

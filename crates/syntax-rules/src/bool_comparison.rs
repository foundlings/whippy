use crate::boolean_expression::{Proof, Site, comparison, literal};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{CmpOp, Expr, Ordering},
};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::bool_comparison",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let (operator, left, right) = comparison(&Expr::cast(node.clone())?)?;
    let lhs = literal(&left);
    let rhs = literal(&right);
    if lhs.is_some() && rhs.is_some() {
        return None;
    }
    let message = match operator {
        CmpOp::Eq { negated } => match (negated, lhs.or(rhs)?) {
            (false, true) => "equality checks against true are unnecessary",
            (false, false) => "equality checks against false can be replaced by a negation",
            (true, false) => "inequality checks against false are unnecessary",
            (true, true) => "inequality checks against true can be replaced by a negation",
        },
        CmpOp::Ord {
            ordering,
            strict: true,
        } => match (ordering, lhs, rhs) {
            (_, None, None) => "order comparisons between booleans can be simplified",
            (Ordering::Less, Some(false), _) | (Ordering::Greater, _, Some(false)) => {
                "greater than checks against false are unnecessary"
            },
            (Ordering::Less, _, Some(true)) | (Ordering::Greater, Some(true), _) => {
                "less than comparison against true can be replaced by a negation"
            },
            _ => return None,
        },
        CmpOp::Ord { strict: false, .. } => return None,
    };
    let mut proof = Proof::default();
    for operand in [left, right] {
        if let Expr::MacroExpr(expression) = operand {
            proof.require(
                expression.macro_call()?.syntax().text_range(),
                whippy_evidence::Want::LocalBooleanCall,
            );
        } else {
            proof.boolean(operand)?;
        }
    }
    proof.finish(node, &LINT, message)
}

#[cfg(test)]
#[path = "tests/bool_comparison.rs"]
mod tests;

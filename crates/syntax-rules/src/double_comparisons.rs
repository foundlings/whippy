use crate::boolean_expression::{Proof, Site, grouped, comparison, logical, operand_key};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{CmpOp, Expr, LogicOp},
};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::double_comparisons",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let (join, first, second) = logical(&Expr::cast(node.clone())?)?;
    let (first, left, right) = comparison(&first)?;
    let (second, repeated_left, repeated_right) = comparison(&second)?;
    if !can_join(join, first, second)
        || operand_key(&left)? != operand_key(&repeated_left)?
        || operand_key(&right)? != operand_key(&repeated_right)?
    {
        return None;
    }
    let mut proof = Proof::default();
    proof.comparison(&left, &right)?;
    proof.comparison(&repeated_left, &repeated_right)?;
    proof.finish(
        &grouped(node),
        &LINT,
        "this binary expression can be simplified",
    )
}

fn can_join(join: LogicOp, first: CmpOp, second: CmpOp) -> bool {
    match (join, first, second) {
        (LogicOp::Or, CmpOp::Eq { negated: false }, CmpOp::Ord { strict: true, .. })
        | (LogicOp::Or, CmpOp::Ord { strict: true, .. }, CmpOp::Eq { negated: false })
        | (LogicOp::And, CmpOp::Eq { negated: true }, CmpOp::Ord { strict: false, .. })
        | (LogicOp::And, CmpOp::Ord { strict: false, .. }, CmpOp::Eq { negated: true }) => true,
        (
            LogicOp::Or,
            CmpOp::Ord {
                ordering: first,
                strict: true,
            },
            CmpOp::Ord {
                ordering: second,
                strict: true,
            },
        )
        | (
            LogicOp::And,
            CmpOp::Ord {
                ordering: first,
                strict: false,
            },
            CmpOp::Ord {
                ordering: second,
                strict: false,
            },
        ) => first != second,
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/double_comparisons.rs"]
mod tests;

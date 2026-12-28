use crate::boolean_expression::{
    Proof, Site, grouped, comparison, literal, logical, negated, operand_key,
};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{CmpOp, Expr, LogicOp, Ordering},
};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::overly_complex_bool_expr",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let expression = Expr::cast(node.clone())?;
    if !contains_logical_root(&expression) || !discards_operand(&expression) {
        return None;
    }
    let mut proof = Proof::default();
    proof.boolean(expression)?;
    proof.finish(
        &grouped(node),
        &LINT,
        "this boolean expression contains a logic bug",
    )
}

fn contains_logical_root(expression: &Expr) -> bool {
    if logical(expression).is_some() {
        return true;
    }
    let mut inner = negated(expression);
    for _ in 0_u8..16 {
        let Some(expression) = inner else {
            return false;
        };
        if logical(&expression).is_some() {
            return true;
        }
        inner = negated(&expression);
    }
    false
}

const ASSIGNMENTS: [u32; 5] = [
    0xaaaa_aaaa,
    0xcccc_cccc,
    0xf0f0_f0f0,
    0xff00_ff00,
    0xffff_0000,
];

/// Each integer bit represents the result for one assignment of five atoms.
/// An atom is unnecessary if toggling only that atom can never change the result.
pub(crate) fn discards_operand(expression: &Expr) -> bool {
    let mut atoms = Vec::new();
    let Some(table) = assignments(expression, &mut atoms, 16) else {
        return false;
    };
    ASSIGNMENTS
        .iter()
        .zip([1, 2, 4, 8, 16])
        .take(atoms.len())
        .any(|(mask, distance)| (table ^ table.wrapping_shl(distance)) & mask == 0)
}

#[derive(PartialEq, Eq)]
enum Atom {
    Path(String),
    Comparison {
        left: String,
        right: String,
        relation: Relation,
    },
}

#[derive(PartialEq, Eq)]
enum Relation {
    Equal,
    Less,
    Greater,
}

fn atom(expression: &Expr) -> Option<(Atom, bool)> {
    if let Some((operator, left, right)) = comparison(expression) {
        let mut left = operand_key(&left)?;
        let mut right = operand_key(&right)?;
        let (mut relation, negated) = match operator {
            CmpOp::Eq { negated } => (Relation::Equal, negated),
            CmpOp::Ord {
                ordering: Ordering::Less,
                strict: true,
            }
            | CmpOp::Ord {
                ordering: Ordering::Greater,
                strict: false,
            } => (
                Relation::Less,
                matches!(operator, CmpOp::Ord { strict: false, .. }),
            ),
            CmpOp::Ord { .. } => (
                Relation::Greater,
                matches!(operator, CmpOp::Ord { strict: false, .. }),
            ),
        };
        if left > right {
            std::mem::swap(&mut left, &mut right);
            relation = match relation {
                Relation::Equal => Relation::Equal,
                Relation::Less => Relation::Greater,
                Relation::Greater => Relation::Less,
            };
        }
        return Some((
            Atom::Comparison {
                left,
                right,
                relation,
            },
            negated,
        ));
    }
    Some((Atom::Path(operand_key(expression)?), false))
}

fn assignments(expression: &Expr, atoms: &mut Vec<Atom>, depth: usize) -> Option<u32> {
    let depth = depth.checked_sub(1)?;
    if let Some(value) = literal(expression) {
        return Some(if value { u32::MAX } else { 0 });
    }
    if let Some(inner) = negated(expression) {
        return Some(!assignments(&inner, atoms, depth)?);
    }
    if let Some((logic, left, right)) = logical(expression) {
        let left = assignments(&left, atoms, depth)?;
        let right = assignments(&right, atoms, depth)?;
        return Some(match logic {
            LogicOp::And => left & right,
            LogicOp::Or => left | right,
        });
    }
    let (atom, negated) = atom(expression)?;
    let index = if let Some(index) = atoms.iter().position(|prior| *prior == atom) {
        index
    } else {
        let index = atoms.len();
        ASSIGNMENTS.get(index)?;
        atoms.push(atom);
        index
    };
    let assignment = *ASSIGNMENTS.get(index)?;
    Some(if negated { !assignment } else { assignment })
}

#[cfg(test)]
#[path = "tests/overly_complex_bool_expr.rs"]
mod tests;

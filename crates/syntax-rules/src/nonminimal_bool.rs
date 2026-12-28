use crate::boolean_expression::{
    Proof, Site, comparison, grouped, is_nested_formula, literal, logical, negated, operand_key,
};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{CmpOp, Expr, LogicOp},
};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::nonminimal_bool",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let expression = Expr::cast(node.clone())?;
    if !matches!(expression, Expr::BinExpr(_) | Expr::PrefixExpr(_))
        || is_nested_formula(node)
        || !simplifiable(&expression)
        || crate::overly_complex_bool_expr::discards_operand(&expression)
    {
        return None;
    }
    let mut proof = Proof::default();
    proof.boolean(expression)?;
    proof.finish(
        &grouped(node),
        &LINT,
        "this boolean expression can be simplified",
    )
}

fn simplifiable(expression: &Expr) -> bool {
    if let Some(inner) = negated(expression) {
        return literal(&inner).is_some()
            || negated(&inner).is_some()
            || comparison(&inner).is_some()
            || logical(&inner).is_some_and(|(_, left, right)| {
                negated(&left).is_some() || negated(&right).is_some()
            });
    }
    if let Some((join, left, right)) = logical(expression) {
        let identity = join == LogicOp::And;
        return literal(&left) == Some(identity)
            || literal(&right) == Some(identity)
            || combine_negations(&left, &right)
            || repeats(&left, &right, join)
            || nested_complement(&left, &right, join)
            || nested_complement(&right, &left, join);
    }
    if let Some((CmpOp::Eq { .. }, left, right)) = comparison(expression) {
        return negated(&left).is_some() || negated(&right).is_some();
    }
    false
}

fn combine_negations(left: &Expr, right: &Expr) -> bool {
    negated(left)
        .zip(negated(right))
        .is_some_and(|(left, right)| logical(&left).is_some() || logical(&right).is_some())
}

fn nested_complement(plain: &Expr, inverted: &Expr, join: LogicOp) -> bool {
    negated(inverted)
        .and_then(|inner| logical(&inner))
        .is_some_and(|(inner, left, right)| {
            inner == join && (same_term(plain, &left) || same_term(plain, &right))
        })
}

fn repeats(left: &Expr, right: &Expr, join: LogicOp) -> bool {
    if ![left, right]
        .iter()
        .any(|expression| logical(expression).is_some_and(|(inner, _, _)| inner == join))
    {
        return same_term(left, right);
    }
    let mut terms = Vec::new();
    for expression in [left, right] {
        visit_terms(expression, join, 16, &mut terms);
    }
    terms
        .iter()
        .enumerate()
        .any(|(index, term)| terms.iter().take(index).any(|prior| same_term(prior, term)))
}

fn visit_terms(expression: &Expr, join: LogicOp, depth: usize, terms: &mut Vec<Expr>) {
    let Some(depth) = depth.checked_sub(1) else {
        return;
    };
    if terms.len() >= 8 {
        return;
    }
    if let Some((inner, left, right)) = logical(expression)
        && inner == join
    {
        visit_terms(&left, join, depth, terms);
        visit_terms(&right, join, depth, terms);
        return;
    }
    terms.push(expression.clone());
}

fn same_term(first: &Expr, second: &Expr) -> bool {
    if let (Some((first, a, b)), Some((second, c, d))) = (comparison(first), comparison(second)) {
        return first == second
            && ((same_operand(&a, &c) && same_operand(&b, &d))
                || (matches!(first, CmpOp::Eq { .. })
                    && same_operand(&a, &d)
                    && same_operand(&b, &c)));
    }
    same_operand(first, second)
}

fn same_operand(left: &Expr, right: &Expr) -> bool {
    operand_key(left).is_some_and(|left| operand_key(right).as_ref() == Some(&left))
}

#[cfg(test)]
#[path = "tests/nonminimal_bool.rs"]
mod tests;

use crate::boolean_expression::{
    Proof, Site, comparison, grouped, is_nested_formula, literal, logical, negated, operand_key,
};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, CmpOp, Expr, LogicOp},
};
use whippy_evidence::Want;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::nonminimal_bool",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    if let Some(call) = ast::MacroCall::cast(node.clone()) {
        return assertion(&call);
    }
    let expression = Expr::cast(node.clone())?;
    if let Some(Expr::MethodCallExpr(call)) = negated(&expression) {
        return predicate(node, &call);
    }
    if let Some(site) = negated_predicate_pair(node, &expression) {
        return Some(site);
    }
    if matches!(expression, Expr::BinExpr(_))
        && let Some(site) = de_morgan(&expression)
    {
        return Some(site);
    }
    if !matches!(expression, Expr::BinExpr(_) | Expr::PrefixExpr(_))
        || is_nested_formula(node)
        || !simplifiable(&expression)
        || crate::overly_complex_bool_expr::discards_operand(&expression)
    {
        return None;
    }
    let mut proof = Proof::default();
    proof.boolean(expression)?;
    proof.finish(&grouped(node), &LINT, MESSAGE)
}

fn negated_predicate_pair(node: &SyntaxNode, expression: &Expr) -> Option<Site> {
    use ast::HasArgList;
    let (operator, left, right) = logical(&negated(expression)?)?;
    let (call, boolean, reversed) = match (left, right) {
        (Expr::MethodCallExpr(call), other) => (call, negated(&other)?, false),
        (other, Expr::MethodCallExpr(call)) => (call, negated(&other)?, true),
        _ => return None,
    };
    let Expr::PathExpr(path) = boolean else {
        return None;
    };
    let name = path.path()?.as_single_name_ref()?;
    let receiver = call.receiver()?;
    if call.arg_list()?.args().next().is_some()
        || !matches!(receiver, Expr::PathExpr(_))
        || node
            .descendants_with_tokens()
            .any(|t| t.kind() == ra_ap_syntax::SyntaxKind::COMMENT)
    {
        return None;
    }
    let inverse = match call.name_ref()?.text() {
        "is_some" => "is_none",
        "is_none" => "is_some",
        "is_ok" => "is_err",
        "is_err" => "is_ok",
        _ => return None,
    };
    let op = match operator {
        LogicOp::And => "||",
        LogicOp::Or => "&&",
    };
    let combine = |term: String| {
        if reversed {
            format!("{name} {op} {term}")
        } else {
            format!("{term} {op} {name}")
        }
    };
    let mut proof = Proof::default();
    let range = call.syntax().text_range();
    proof.require(range, Want::Boolean);
    proof.require(path.syntax().text_range(), Want::Boolean);
    Some(proof.finish(node, &LINT, MESSAGE)?.with_inversion(
        range,
        combine(format!("{receiver}.{inverse}()")),
        combine(format!("!{call}")),
    ))
}

const MESSAGE: &str = "this boolean expression can be simplified";

fn simple(name: &str) -> bool {
    matches!(name, "is_ok" | "is_err" | "is_some" | "is_none")
}

fn predicate(node: &SyntaxNode, call: &ast::MethodCallExpr) -> Option<Site> {
    let name = call.name_ref()?;
    let closure = matches!(name.text(), "is_some_and" | "is_none_or");
    if !closure && !simple(name.text()) {
        return None;
    }
    let mut proof = Proof::default();
    proof.require(call.syntax().text_range(), Want::NegatablePredicate);
    let site = proof.finish(&grouped(node), &LINT, MESSAGE)?;
    if closure {
        site.since(node, (1, 82))
    } else {
        Some(site)
    }
}

fn assertion(call: &ast::MacroCall) -> Option<Site> {
    let name = call.path()?.segment()?.name_ref()?;
    if !matches!(name.text(), "assert" | "debug_assert") {
        return None;
    }
    let tree = call.token_tree()?;
    let mut tokens = tree
        .syntax()
        .children_with_tokens()
        .filter(|part| !part.kind().is_trivia())
        .skip(1);
    let bang = tokens.next()?.into_token()?;
    if bang.text() != "!" {
        return None;
    }
    // Only top-level tokens participate. The worker checks the parsed
    // condition and the actual macro and method identities.
    let mut last = None;
    let mut found = false;
    for part in tokens {
        if let Some(token) = part.as_token() {
            if matches!(token.text(), "," | ")" | "]" | "}") {
                break;
            }
            found |= simple(token.text());
        }
        last = Some(part.text_range().end());
    }
    if !found {
        return None;
    }
    let mut proof = Proof::default();
    proof.require(call.syntax().text_range(), Want::NegatablePredicate);
    let range = TextRange::new(bang.text_range().start(), last?);
    Some(proof.finish(call.syntax(), &LINT, MESSAGE)?.at(range))
}

// Moving the common negation out retains operand order and short-circuiting.
// A compound final term also removes a pair of grouping operations.
fn de_morgan(expression: &Expr) -> Option<Site> {
    let (join, mut left, right) = logical(expression)?;
    let (inner, first, second) = logical(&negated(&right)?)?;
    if join != inner || logical(&first).is_some() || logical(&second).is_some() {
        return None;
    }
    let mut proof = Proof::default();
    for _ in 0..5usize {
        let term = if let Some((op, head, tail)) = logical(&left) {
            if op != join {
                return None;
            }
            left = head;
            tail
        } else {
            let operand = negated(&left)?;
            proof.require(operand.syntax().text_range(), Want::Boolean);
            if crate::overly_complex_bool_expr::discards_operand(expression) {
                return None;
            }
            return proof.finish(&grouped(expression.syntax()), &LINT, MESSAGE);
        };
        let operand = negated(&term)?;
        proof.require(operand.syntax().text_range(), Want::Boolean);
    }
    None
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

/// The comparison proof must still establish a common primitive integer type.
pub fn cast_edit(node: &SyntaxNode) -> Option<String> {
    let Expr::BinExpr(binary) = negated(&Expr::cast(node.clone())?)? else {
        return None;
    };
    let (_, left, right) = comparison(&Expr::BinExpr(binary.clone()))?;
    if !matches!(left, Expr::CastExpr(_)) {
        return None;
    }
    let left = left.syntax();
    let right = right.syntax();
    match binary.op_token()?.text() {
        ">=" => Some(format!("(({left}) < {right})")),
        "<=" => Some(format!("({left} > {right})")),
        _ => None,
    }
}

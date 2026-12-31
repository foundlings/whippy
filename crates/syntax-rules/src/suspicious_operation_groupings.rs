//! A direct field operation that is the unique mismatch in a related chain.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::suspicious_operation_groupings",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Clone)]
struct Operation {
    kind: ast::BinaryOp,
    range: TextRange,
    left: [String; 2],
    right: [String; 2],
}

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Candidate> {
    let expression = ast::BinExpr::cast(node.clone())?;
    let chain_kind = expression.op_kind()?;
    if !is_chain_operator(chain_kind) || has_same_chain_parent(node, chain_kind) {
        return None;
    }

    let mut terms = Vec::new();
    flatten_chain(ast::Expr::BinExpr(expression), chain_kind, &mut terms);
    let mut operations = Vec::new();
    for term in terms {
        let Some(binary) = as_binary(term) else {
            continue;
        };
        let Some(kind) = binary.op_kind() else {
            continue;
        };
        if !is_operation_operator(kind) {
            continue;
        }
        let (Some(left), Some(right)) =
            (binary.lhs().and_then(field), binary.rhs().and_then(field))
        else {
            operations.push(Operation {
                kind,
                range: binary.syntax().text_range(),
                left: [String::new(), String::new()],
                right: [String::new(), String::new()],
            });
            continue;
        };
        operations.push(Operation {
            kind,
            range: binary.syntax().text_range(),
            left,
            right,
        });
    }

    let mut seen_kinds = Vec::new();
    for operation in &operations {
        if seen_kinds.contains(&operation.kind) {
            continue;
        }
        seen_kinds.push(operation.kind);
        let group: Vec<_> = operations
            .iter()
            .filter(|candidate| candidate.kind == operation.kind)
            .collect();
        if let Some(anomaly) = unique_outlier(&group) {
            return Some(Candidate {
                lint: &LINT,
                range: anomaly.range,
                message: "this operation differs from the surrounding field groupings",
            });
        }
    }
    None
}

fn is_chain_operator(operator: ast::BinaryOp) -> bool {
    matches!(
        operator,
        ast::BinaryOp::LogicOp(ast::LogicOp::And | ast::LogicOp::Or)
            | ast::BinaryOp::ArithOp(ast::ArithOp::Add | ast::ArithOp::Sub)
    )
}

fn is_operation_operator(operator: ast::BinaryOp) -> bool {
    matches!(
        operator,
        ast::BinaryOp::CmpOp(_) | ast::BinaryOp::ArithOp(ast::ArithOp::Mul)
    )
}

fn has_same_chain_parent(node: &SyntaxNode, operator: ast::BinaryOp) -> bool {
    let mut parent = node.parent();
    while let Some(current) = parent {
        if let Some(binary) = ast::BinExpr::cast(current.clone()) {
            return binary.op_kind() == Some(operator);
        }
        if !ast::ParenExpr::can_cast(current.kind()) {
            return false;
        }
        parent = current.parent();
    }
    false
}

fn flatten_chain(expression: ast::Expr, operator: ast::BinaryOp, output: &mut Vec<ast::Expr>) {
    let expression = ungroup(expression);
    if let ast::Expr::BinExpr(binary) = &expression
        && binary.op_kind() == Some(operator)
    {
        if let Some(left) = binary.lhs() {
            flatten_chain(left, operator, output);
        }
        if let Some(right) = binary.rhs() {
            flatten_chain(right, operator, output);
        }
    } else {
        output.push(expression);
    }
}

fn as_binary(expression: ast::Expr) -> Option<ast::BinExpr> {
    match ungroup(expression) {
        ast::Expr::BinExpr(binary) => Some(binary),
        _ => None,
    }
}

fn ungroup(mut expression: ast::Expr) -> ast::Expr {
    loop {
        match expression {
            ast::Expr::ParenExpr(paren) => match paren.expr() {
                Some(inner) => expression = inner,
                None => return ast::Expr::ParenExpr(paren),
            },
            _ => return expression,
        }
    }
}

fn field(expression: ast::Expr) -> Option<[String; 2]> {
    let ast::Expr::FieldExpr(access) = ungroup(expression) else {
        return None;
    };
    let ast::Expr::PathExpr(path) = ungroup(access.expr()?) else {
        return None;
    };
    let root = path.path()?.as_single_name_ref()?.text().to_string();
    let field = access.name_ref()?.text().to_string();
    Some([root, field])
}

fn unique_outlier<'operation>(group: &[&'operation Operation]) -> Option<&'operation Operation> {
    if group.len() < 2 {
        return None;
    }
    let mut expected_difference = None;
    let mut anomaly = None;
    for operation in group {
        let Some((left_root, right_root)) = operation.left.first().zip(operation.right.first())
        else {
            return None;
        };
        if left_root.is_empty() || right_root.is_empty() || left_root == right_root {
            return None;
        }
        let differences: Vec<_> = operation
            .left
            .iter()
            .zip(&operation.right)
            .enumerate()
            .filter_map(|(index, (left, right))| (left != right).then_some(index))
            .collect();
        match differences.as_slice() {
            [only] => {
                if expected_difference.is_some_and(|expected| expected != *only) {
                    return None;
                }
                expected_difference = Some(*only);
            },
            [first, second] if anomaly.is_none() => anomaly = Some((operation, *first, *second)),
            _ => return None,
        }
    }
    let (operation, first, second) = anomaly?;
    let expected = expected_difference?;
    (first == expected || second == expected).then_some(operation)
}

#[cfg(test)]
#[path = "tests/suspicious_operation_groupings.rs"]
mod tests;

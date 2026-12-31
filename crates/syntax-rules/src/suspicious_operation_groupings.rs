//! A direct field operation that is the unique mismatch in a related chain.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::suspicious_operation_groupings",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

struct Operation {
    kind: ast::BinaryOp,
    range: TextRange,
    fields: Option<([String; 2], [String; 2])>,
    ends_prefix: bool,
}

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Candidate> {
    let expression = ast::BinExpr::cast(node.clone())?;
    let chain_kind = expression.op_kind()?;
    if !is_chain_operator(chain_kind) || has_same_chain_parent(node, chain_kind) {
        return None;
    }

    // Only a written left subtree can establish a shorter prefix.
    let mut ends = std::collections::BTreeSet::new();
    let mut cursor = expression.clone();
    loop {
        ends.insert(ungroup(cursor.rhs()?).syntax().text_range().end());
        let Some(left) = cursor.lhs().and_then(as_binary) else {
            break;
        };
        if left.op_kind() != Some(chain_kind) {
            break;
        }
        cursor = left;
    }
    let mut terms = Vec::new();
    flatten_chain(ast::Expr::BinExpr(expression), chain_kind, &mut terms);
    let mut operations = Vec::new();
    for term in terms {
        let ends_prefix = ends.contains(&term.syntax().text_range().end());
        let Some(binary) = as_binary(term) else {
            continue;
        };
        let Some(kind) = binary.op_kind() else {
            continue;
        };
        if !is_operation_operator(kind) {
            continue;
        }
        operations.push(Operation {
            kind,
            range: binary.syntax().text_range(),
            fields: binary
                .lhs()
                .and_then(field)
                .zip(binary.rhs().and_then(field)),
            ends_prefix,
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
        if let Some(anomaly) = first_outlier(&group) {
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

fn first_outlier<'a>(group: &[&'a Operation]) -> Option<&'a Operation> {
    let mut aligned = false;
    let mut crossed = None;
    for &operation in group {
        let ([left, lhs], [right, rhs]) = operation.fields.as_ref()?;
        if left == right {
            return None;
        }
        if lhs == rhs {
            aligned = true;
        } else if crossed.replace(operation).is_some() {
            return None;
        }
        if aligned && operation.ends_prefix && crossed.is_some() {
            return crossed;
        }
    }
    None
}

#[cfg(test)]
#[path = "tests/suspicious_operation_groupings.rs"]
mod tests;

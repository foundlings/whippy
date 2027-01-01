use crate::{SourceEdit, option_transform::{Container, Proof}};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardVariant};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::option_if_let_else",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    proof: crate::option_transform::Site,
    edit: SourceEdit,
}

impl Site {
    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.proof.questions()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, &SourceEdit)> {
        self.proof.check(facts).map(|candidate| (candidate, &self.edit))
    }
}

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let expression = ast::IfExpr::cast(node.clone())?;
    if expression
        .syntax()
        .parent()
        .and_then(ast::IfExpr::cast)
        .is_some_and(|parent| {
            matches!(parent.else_branch(), Some(ast::ElseBranch::IfExpr(nested)) if nested == expression)
        })
        || in_const_context(node)
        || has_escaping_control_flow(node)
        || has_macro(node)
    {
        return None;
    }
    let ast::Expr::LetExpr(condition) = expression.condition()? else {
        return None;
    };
    let (binding, some) = some_binding(condition.pat()?)?;
    let scrutinee = condition.expr()?;
    let then_branch = expression.then_branch()?;
    let ast::ElseBranch::Block(else_branch) = expression.else_branch()? else {
        return None;
    };
    let then_value = lower_then(&then_branch, &binding)?;
    let fallback = lower_fallback(&else_branch)?;
    let edit_body = then_value.closure_body;
    let replacement = format!(
        "{}.map_or({}, |{}| {})",
        scrutinee.syntax().text(),
        fallback.syntax().text(),
        binding,
        edit_body
    );
    let proof = crate::option_transform::Site::new(
        expression.syntax(),
        &LINT,
        "use Option::map_or instead of an if let/else",
        [
            Proof::variant(&some, StandardVariant::OptionSome),
            Proof::option_type(&scrutinee),
            Proof::same_types(&then_value.value, &fallback),
        ],
    );
    let range = proof.range;
    Some(Site {
        range,
        proof,
        edit: SourceEdit { range, replacement },
    })
}

struct ThenValue {
    value: ast::Expr,
    closure_body: String,
}

fn some_binding(pattern: ast::Pat) -> Option<(String, ast::PathExpr)> {
    let ast::Pat::TupleStructPat(pattern) = pattern else {
        return None;
    };
    let path = pattern.path()?;
    if path.segment()?.name_ref()?.text() != "Some" {
        return None;
    }
    let mut fields = pattern.fields();
    let ast::Pat::IdentPat(binding) = fields.next()? else {
        return None;
    };
    if fields.next().is_some()
        || binding.mut_token().is_some()
        || binding.ref_token().is_some()
        || binding.pat().is_some()
    {
        return None;
    }
    Some((binding.name()?.text().to_string(), path))
}

fn lower_then(block: &ast::BlockExpr, binding: &str) -> Option<ThenValue> {
    let statements = block.stmt_list()?.statements().collect::<Vec<_>>();
    let tail = block.stmt_list()?.tail_expr()?;
    if statements.is_empty() {
        if tuple_pair(&tail, "true", |value| is_path(value, binding)) {
            return Some(ThenValue {
                closure_body: tail.syntax().text().to_string(),
                value: tail,
            });
        }
        return None;
    }
    let [ast::Stmt::LetStmt(local)] = statements.as_slice() else {
        return None;
    };
    let ast::Pat::IdentPat(local_binding) = local.pat()? else {
        return None;
    };
    if local_binding.mut_token().is_some()
        || local_binding.ref_token().is_some()
        || local_binding.pat().is_some()
    {
        return None;
    }
    let local_name = local_binding.name()?.text().to_string();
    let initializer = local.initializer()?;
    if !product_of(&initializer, binding, binding) || !product_of(&tail, &local_name, &local_name) {
        return None;
    }
    let block_text = block.syntax().text().to_string();
    let inner = block_text.get(1..block_text.len().checked_sub(1)?)?;
    Some(ThenValue {
        value: tail,
        closure_body: format!("{{{inner}}}"),
    })
}

fn lower_fallback(block: &ast::BlockExpr) -> Option<ast::Expr> {
    if block.stmt_list()?.statements().next().is_some() {
        return None;
    }
    let value = block.stmt_list()?.tail_expr()?;
    if is_numeric_literal(&value) || tuple_pair_literal(&value, "false") {
        Some(value)
    } else {
        None
    }
}

fn tuple_pair(
    expression: &ast::Expr,
    first: &str,
    second_matches: impl FnOnce(&ast::Expr) -> bool,
) -> bool {
    let ast::Expr::TupleExpr(tuple) = expression else {
        return false;
    };
    let mut values = tuple.fields();
    values.next().is_some_and(|value| literal_text(&value) == Some(first))
        && values.next().is_some_and(|value| second_matches(&value))
        && values.next().is_none()
}

fn tuple_pair_literal(expression: &ast::Expr, first: &str) -> bool {
    tuple_pair(expression, first, |value| {
        matches!(value, ast::Expr::Literal(_))
            && value.syntax().text().to_string().starts_with('"')
    })
}

fn literal_text(expression: &ast::Expr) -> Option<String> {
    let ast::Expr::Literal(literal) = expression else {
        return None;
    };
    Some(literal.syntax().text().to_string())
}

fn is_numeric_literal(expression: &ast::Expr) -> bool {
    matches!(expression, ast::Expr::Literal(_))
        && expression
            .syntax()
            .text()
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_digit())
}

fn is_path(expression: &ast::Expr, expected: &str) -> bool {
    let ast::Expr::PathExpr(path) = expression else {
        return false;
    };
    path.path()
        .and_then(|path| path.segment())
        .and_then(|segment| segment.name_ref())
        .is_some_and(|name| name.text() == expected)
}

fn product_of(expression: &ast::Expr, left_name: &str, right_name: &str) -> bool {
    let ast::Expr::BinExpr(binary) = expression else {
        return false;
    };
    binary.op_kind() == Some(ast::BinaryOp::ArithOp(ast::ArithOp::Mul))
        && binary.lhs().is_some_and(|left| is_path(&left, left_name))
        && binary.rhs().is_some_and(|right| is_path(&right, right_name))
}

fn in_const_context(node: &SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        ast::Fn::cast(ancestor.clone()).is_some_and(|function| function.const_token().is_some())
            || ast::BlockExpr::cast(ancestor.clone())
                .is_some_and(|block| block.const_token().is_some())
            || ancestor.kind() == ra_ap_syntax::SyntaxKind::CONST
            || ancestor.kind() == ra_ap_syntax::SyntaxKind::STATIC
    })
}

fn has_escaping_control_flow(node: &SyntaxNode) -> bool {
    node.descendants().any(|descendant| {
        ast::ReturnExpr::can_cast(descendant.kind())
            || ast::BreakExpr::can_cast(descendant.kind())
            || ast::ContinueExpr::can_cast(descendant.kind())
            || ast::TryExpr::can_cast(descendant.kind())
            || ast::AwaitExpr::can_cast(descendant.kind())
            || ast::YieldExpr::can_cast(descendant.kind())
    })
}

fn has_macro(node: &SyntaxNode) -> bool {
    node.descendants()
        .any(|descendant| ast::MacroExpr::can_cast(descendant.kind()))
}

#[cfg(test)]
#[path = "tests/option_if_let_else.rs"]
mod tests;

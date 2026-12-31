use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, ast,
    ast::{HasArgList, HasName},
};
use whippy_evidence::StandardItem;
use whippy_levels::Lint;

use crate::option_transform::{Container, Proof, Site, one, pair, path};
use crate::extraction::ungroup;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_option_as_slice",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let expression = ast::Expr::cast(node.clone())?;
    match expression {
        ast::Expr::MatchExpr(expression) => lower_match(&expression),
        ast::Expr::IfExpr(expression) => lower_if(&expression),
        ast::Expr::MethodCallExpr(expression) => lower_call(&expression),
        _ => None,
    }
}

fn lower_match(expression: &ast::MatchExpr) -> Option<Site> {
    let scrutinee = expression.expr()?;
    let mut proofs = option_as_ref(scrutinee)?;
    let arms = expression.match_arm_list()?.arms().collect::<Vec<_>>();
    if arms.len() != 2 || arms.iter().any(|arm| arm.guard().is_some()) {
        return None;
    }
    let first = arms.first()?;
    let second = arms.get(1)?;
    let (some, none, binding) = match (some_binding(first.pat()?), none_pattern(second.pat()?)) {
        (Some(binding), true) => (first, second, binding),
        _ => match (some_binding(second.pat()?), none_pattern(first.pat()?)) {
            (Some(binding), true) => (second, first, binding),
            _ => return None,
        },
    };
    if !empty_slice(&none.expr()?) {
        return None;
    }
    let body = ungroup(some.expr()?)?;
    from_ref_call(body, &binding, &mut proofs)?;
    site(expression.syntax(), proofs)
}

fn lower_if(expression: &ast::IfExpr) -> Option<Site> {
    let ast::Expr::LetExpr(condition) = expression.condition()? else {
        return None;
    };
    let binding = some_binding(condition.pat()?)?;
    let mut proofs = option_as_ref(condition.expr()?)?;
    let body = tail(&expression.then_branch()?)?;
    from_ref_call(body, &binding, &mut proofs)?;
    let ast::ElseBranch::Block(otherwise) = expression.else_branch()? else {
        return None;
    };
    if !empty_slice(&tail(&otherwise)?) {
        return None;
    }
    site(expression.syntax(), proofs)
}

fn lower_call(call: &ast::MethodCallExpr) -> Option<Site> {
    let name = call.name_ref()?.text().to_string();
    if matches!(name.as_str(), "map_or" | "map_or_else") {
        let (fallback, mapper) = pair(call)?;
        let mut proofs = option_as_ref(call.receiver()?)?;
        mapper_proof(mapper, &mut proofs)?;
        if name == "map_or" {
            if !empty_slice(&fallback) {
                return None;
            }
        } else {
            fallback_proof(fallback, &mut proofs)?;
        }
        proofs.push(Proof::named_method(
            call,
            Container::Option,
            if name == "map_or" {
                "map_or"
            } else {
                "map_or_else"
            },
        ));
        return site(call.syntax(), proofs);
    }
    if name != "unwrap_or_default" || call.arg_list()?.args().next().is_some() {
        return None;
    }
    let ast::Expr::MethodCallExpr(map) = call.receiver()? else {
        return None;
    };
    if map.name_ref()?.text() != "map" {
        return None;
    }
    let mapper = one(&map)?;
    let mut proofs = option_as_ref(map.receiver()?)?;
    mapper_proof(mapper, &mut proofs)?;
    proofs.push(Proof::named_method(&map, Container::Option, "map"));
    proofs.push(Proof::named_method(
        call,
        Container::Option,
        "unwrap_or_default",
    ));
    site(call.syntax(), proofs)
}

fn option_as_ref(expression: ast::Expr) -> Option<Vec<Proof>> {
    let ast::Expr::MethodCallExpr(call) = ungroup(expression)? else {
        return None;
    };
    if call.name_ref()?.text() != "as_ref" || call.arg_list()?.args().next().is_some() {
        return None;
    }
    Some(vec![
        Proof::unadjusted(&call.receiver()?, Container::Option),
        Proof::named_method(&call, Container::Option, "as_ref"),
    ])
}

fn mapper_proof(expression: ast::Expr, proofs: &mut Vec<Proof>) -> Option<()> {
    let path = path(expression)?;
    let path_text = compact(path.syntax());
    if path.path()?.qualifier().is_some()
        && !matches!(
            path_text.as_str(),
            "std::slice::from_ref" | "core::slice::from_ref"
        )
    {
        return None;
    }
    proofs.push(Proof::standard(&path, StandardItem::SliceFromRef));
    Some(())
}

fn from_ref_call(expression: ast::Expr, binding: &str, proofs: &mut Vec<Proof>) -> Option<()> {
    let ast::Expr::CallExpr(call) = expression else {
        return None;
    };
    let function = path(call.expr()?)?;
    let path_text = compact(function.syntax());
    if function.path()?.qualifier().is_some()
        && !matches!(
            path_text.as_str(),
            "std::slice::from_ref" | "core::slice::from_ref"
        )
    {
        return None;
    }
    let argument = path(one(&call)?)?;
    if argument.path()?.qualifier().is_some()
        || argument.path()?.segment()?.name_ref()?.text() != binding
    {
        return None;
    }
    proofs.push(Proof::standard(&call, StandardItem::SliceFromRef));
    Some(())
}

fn fallback_proof(expression: ast::Expr, proofs: &mut Vec<Proof>) -> Option<()> {
    match ungroup(expression)? {
        ast::Expr::PathExpr(path) => {
            proofs.push(Proof::standard(&path, StandardItem::DefaultMethod));
            Some(())
        },
        ast::Expr::ClosureExpr(closure) => {
            if empty_slice(&closure.body()?) {
                Some(())
            } else {
                None
            }
        },
        _ => None,
    }
}

fn some_binding(pattern: ast::Pat) -> Option<String> {
    let ast::Pat::TupleStructPat(pattern) = pattern else {
        return None;
    };
    if pattern.path()?.segment()?.name_ref()?.text() != "Some" {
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
    Some(binding.name()?.text().to_string())
}

fn none_pattern(pattern: ast::Pat) -> bool {
    match pattern {
        ast::Pat::IdentPat(binding) => {
            binding.pat().is_none()
                && binding.mut_token().is_none()
                && binding.ref_token().is_none()
                && binding.name().is_some_and(|name| name.text() == "None")
        },
        ast::Pat::PathPat(path) => path
            .path()
            .and_then(|path| path.segment())
            .and_then(|segment| segment.name_ref())
            .is_some_and(|name| name.text() == "None"),
        _ => false,
    }
}

fn empty_slice(expression: &ast::Expr) -> bool {
    let ast::Expr::RefExpr(reference) = expression else {
        return false;
    };
    if reference.mut_token().is_some() {
        return false;
    }
    let (array, zero_end) = match reference.expr() {
        Some(ast::Expr::ArrayExpr(array)) => (array, false),
        Some(ast::Expr::IndexExpr(index)) => {
            let Some(ast::Expr::ArrayExpr(array)) = index.base() else {
                return false;
            };
            let Some(ast::Expr::RangeExpr(range)) = index.index() else {
                return false;
            };
            match compact(range.syntax()).as_str() {
                ".." => (array, false),
                "..0" => (array, true),
                _ => return false,
            }
        },
        _ => return false,
    };
    let ast::ArrayExprKind::ElementList(mut elements) = array.kind() else {
        return false;
    };
    if zero_end {
        elements.all(|element| matches!(element, ast::Expr::Literal(_)))
    } else {
        elements.next().is_none()
    }
}

fn compact(node: &SyntaxNode) -> String {
    node.text()
        .to_string()
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect()
}

fn tail(block: &ast::BlockExpr) -> Option<ast::Expr> {
    let mut statements = block.stmt_list()?.statements();
    if statements.next().is_some() {
        return None;
    }
    block.stmt_list()?.tail_expr()
}

fn site(node: &SyntaxNode, proofs: Vec<Proof>) -> Option<Site> {
    let minimum = if in_const_context(node) {
        (1, 84)
    } else {
        (1, 75)
    };
    Site::new(
        node,
        &LINT,
        "manual implementation of `Option::as_slice`",
        proofs,
    )
    .with_minimum(node, minimum)
}

fn in_const_context(node: &SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        matches!(
            ancestor.kind(),
            SyntaxKind::CONST
                | SyntaxKind::STATIC
                | SyntaxKind::CONST_ARG
                | SyntaxKind::ARRAY_TYPE
                | SyntaxKind::VARIANT
        ) || ast::Fn::cast(ancestor.clone())
            .is_some_and(|function| function.const_token().is_some())
            || ast::BlockExpr::cast(ancestor.clone())
                .is_some_and(|block| block.const_token().is_some())
            || ast::ClosureExpr::cast(ancestor.clone())
                .is_some_and(|closure| closure.const_token().is_some())
    })
}

#[cfg(test)]
#[path = "tests/manual_option_as_slice.rs"]
mod tests;

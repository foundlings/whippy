use crate::string_sites::{fact, Site};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::collapsible_str_replace",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(node: &SyntaxNode) -> Option<Site> {
    let outer = ast::MethodCallExpr::cast(node.clone())?;
    if outer.name_ref()?.text() != "replace" {
        return None;
    }
    if let Some(parent) = outer.syntax().parent().and_then(ast::MethodCallExpr::cast)
        && parent
            .name_ref()
            .is_some_and(|name| name.text() == "replace")
    {
        return None;
    }
    let args = |call: &ast::MethodCallExpr| -> Option<(ast::Expr, ast::Expr)> {
        let mut values = call.arg_list()?.args();
        let from = values.next()?;
        let to = values.next()?;
        if !matches!(
            to,
            ast::Expr::Literal(_) | ast::Expr::PathExpr(_) | ast::Expr::FieldExpr(_)
        ) {
            return None;
        }
        values.next().is_none().then_some((from, to))
    };
    let (outer_from, outer_to) = args(&outer)?;
    let mut chain = vec![(
        outer.clone(),
        outer_from,
        outer_to.syntax().text().to_string(),
    )];
    let mut receiver = outer.receiver()?;
    loop {
        let Some(inner) = ast::MethodCallExpr::cast(receiver.syntax().clone()) else {
            break;
        };
        if inner.name_ref()?.text() != "replace" {
            break;
        }
        let (from, to) = args(&inner)?;
        chain.push((inner.clone(), from, to.syntax().text().to_string()));
        receiver = inner.receiver()?;
    }
    if chain.len() < 2 || !crate::written_msrv::supports_at(node, (1, 58)) {
        return None;
    }
    let mut source_order = chain;
    source_order.reverse();
    let mut group: Vec<(ast::MethodCallExpr, ast::Expr)> = Vec::new();
    let mut group_output: Option<String> = None;
    for (call, from, output) in source_order {
        if !possible_character(&from) {
            if group.len() >= 2 {
                break;
            }
            group.clear();
            group_output = None;
            continue;
        }
        if group_output.as_ref().is_some_and(|prior| prior != &output) {
            if group.len() >= 2 {
                break;
            }
            group.clear();
        }
        if group
            .iter()
            .any(|(_, prior)| prior.syntax().text() == from.syntax().text())
        {
            if group.len() >= 2 {
                break;
            }
            group.clear();
        }
        group_output = Some(output);
        group.push((call, from));
    }
    if group.len() < 2 {
        return None;
    }
    let first = group.first()?;
    let mut requirements = Vec::with_capacity(group.len().saturating_mul(2));
    for (call, from) in &group {
        requirements.push(fact(call, StringFact::StrMethod));
        requirements.push(fact(from, StringFact::Character));
    }
    let name_start = first.0.name_ref()?.syntax().text_range().start();
    let report_range = TextRange::new(name_start, outer.syntax().text_range().end());
    Some(Site::new(
        &LINT,
        report_range,
        "consecutive string replacements use the same replacement",
        requirements,
    ))
}

fn possible_character(expression: &ast::Expr) -> bool {
    if let ast::Expr::Literal(literal) = expression {
        return matches!(literal.kind(), ast::LiteralKind::Char(_));
    }
    !matches!(
        expression,
        ast::Expr::ArrayExpr(_) | ast::Expr::TupleExpr(_) | ast::Expr::ClosureExpr(_)
    )
}

#[cfg(test)]
#[path = "tests/collapsible_str_replace.rs"]
mod tests;

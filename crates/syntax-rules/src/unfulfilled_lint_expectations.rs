use crate::too_many_arguments::Signature;
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast, ast::HasAttrs};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "unfulfilled_lint_expectations",
    groups: &[],
    default: whippy_levels::Level::Warn,
};

/// Only inspect targets still pending after all nested checks have run.
#[must_use]
pub fn check(name: &str, range: TextRange, signatures: &[Signature]) -> Option<Candidate> {
    signatures
        .iter()
        .any(|s| {
            (name == crate::too_many_arguments::LINT.name
                || (name == "clippy::needless_pass_by_value" && s.plain_async))
                && s.attributes
                    .is_some_and(|attrs| attrs.contains_range(range))
        })
        .then(|| unfulfilled(range))
}

#[must_use]
pub fn parameter(
    name: &str,
    range: TextRange,
    parameters: &[crate::unused_variables::Parameter],
    facts: &whippy_evidence::Facts,
) -> Option<Candidate> {
    (name == crate::unused_variables::LINT.name
        && parameters
            .iter()
            .any(|param| param.proves_read(range, facts)))
    .then(|| unfulfilled(range))
}

/// Returns the direct attribute region for a simple, proven slice accessor.
#[must_use]
pub fn slice_accessor(node: &SyntaxNode) -> Option<TextRange> {
    let function = ast::Fn::cast(node.clone())?;
    if !matches!(node.parent()?.kind(), SyntaxKind::SOURCE_FILE | SyntaxKind::ITEM_LIST)
        || function.abi().is_some()
    {
        return None;
    }
    let attrs: Vec<_> = function.attrs().collect();
    if attrs.is_empty()
        || attrs.iter().any(|attr| {
            !matches!(
                attr.simple_name().as_deref(),
                Some("expect" | "allow" | "warn" | "deny" | "forbid")
            )
        })
        || !attrs.iter().any(|attr| {
            attr.simple_name().as_deref() == Some("expect")
                && attr.syntax().text().to_string().contains("clippy::indexing_slicing")
        })
    {
        return None;
    }
    let list = function.param_list()?;
    let mut receiver = None;
    for param in list.params() {
        let ast::Type::RefType(reference) = param.ty()? else {
            continue;
        };
        if reference.mut_token().is_some()
            || !matches!(reference.ty()?, ast::Type::SliceType(_))
        {
            continue;
        }
        let ast::Pat::IdentPat(binding) = param.pat()? else {
            return None;
        };
        if binding.at_token().is_some()
            || binding.ref_token().is_some()
            || binding.mut_token().is_some()
            || receiver.replace(binding.name()?.text().to_owned()).is_some()
        {
            return None;
        }
    }
    let receiver = receiver?;
    let body = function.body()?;
    let statements: Vec<_> = body.stmt_list()?.statements().collect();
    let expression = match (body.tail_expr(), statements.as_slice()) {
        (Some(expression), []) => expression,
        (None, [ast::Stmt::ExprStmt(statement)]) => statement.expr()?,
        _ => return None,
    };
    let call = ast::MethodCallExpr::cast(expression.syntax().clone())?;
    if !ast::PathExpr::cast(call.receiver()?.syntax().clone()).is_some_and(|path| {
        path.path()
            .and_then(|path| path.as_single_name_ref())
            .is_some_and(|name| name.text() == receiver)
    }) {
        return None;
    }
    let method = call.name_ref()?.text();
    let args: Vec<_> = call.arg_list()?.args().collect();
    let valid_argument = match (method, args.as_slice()) {
        ("first", []) => true,
        ("get", [arg]) => {
            ast::PathExpr::cast(arg.syntax().clone())
                .and_then(|path| path.path())
                .and_then(|path| path.as_single_name_ref())
                .is_some()
                || ast::Expr::Literal(ast::LiteralExpr::cast(arg.syntax().clone())?)
                    .literal_kind()
                    == Some(ast::LiteralKind::IntNumber)
        }
        _ => false,
    };
    valid_argument.then(|| {
        TextRange::new(node.text_range().start(), crate::item_span(node)?.start())
    })?
}

#[must_use]
pub fn indexing(name: &str, range: TextRange, accessors: &[TextRange]) -> Option<Candidate> {
    (name == "clippy::indexing_slicing"
        && accessors.iter().any(|accessor| accessor.contains_range(range)))
    .then(|| unfulfilled(range))
}

fn unfulfilled(range: TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "this lint expectation is unfulfilled",
    }
}

#[cfg(test)]
#[path = "tests/unfulfilled_lint_expectations.rs"]
mod tests;

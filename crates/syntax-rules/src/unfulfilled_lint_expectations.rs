use crate::too_many_arguments::Signature;
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, HasArgList, HasAttrs, HasName},
};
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
    if !matches!(
        node.parent()?.kind(),
        SyntaxKind::SOURCE_FILE | SyntaxKind::ITEM_LIST
    ) || function.abi().is_some()
    {
        return None;
    }
    let mut expected = false;
    for attr in function.attrs() {
        match attr.simple_name().as_deref() {
            Some("expect") => expected = true,
            Some("allow" | "warn" | "deny" | "forbid" | "doc") => {},
            _ => return None,
        }
    }
    // The caller checks the exact pending lint name. Indexing in a
    // signature or const argument could also satisfy the expectation.
    if !expected
        || node.descendants().any(|part| {
            ast::IndexExpr::can_cast(part.kind())
                || ast::MacroCall::can_cast(part.kind())
                || ast::ClosureExpr::can_cast(part.kind())
                || ast::Attr::cast(part).is_some_and(|attr| {
                    matches!(
                        attr.simple_name().as_deref(),
                        Some("cfg" | "cfg_attr" | "test")
                    )
                })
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
        if reference.mut_token().is_some() || !matches!(reference.ty()?, ast::Type::SliceType(_)) {
            continue;
        }
        let ast::Pat::IdentPat(binding) = param.pat()? else {
            return None;
        };
        if binding.at_token().is_some()
            || binding.ref_token().is_some()
            || binding.mut_token().is_some()
            || receiver
                .replace(binding.name()?.text().to_owned())
                .is_some()
        {
            return None;
        }
    }
    let receiver = receiver?;
    let body = function.body()?.stmt_list()?;
    let mut statements = body.statements();
    let expression = match (body.tail_expr(), statements.next(), statements.next()) {
        (Some(expression), None, None) => expression,
        (None, Some(ast::Stmt::ExprStmt(statement)), None) => statement.expr()?,
        _ => return None,
    };
    let ast::Expr::MethodCallExpr(call) = expression else {
        return None;
    };
    let ast::Expr::PathExpr(path) = call.receiver()? else {
        return None;
    };
    if path.path()?.as_single_name_ref()?.text() != receiver {
        return None;
    }
    let args = call.arg_list()?;
    let mut args = args.args();
    match (call.name_ref()?.text(), args.next(), args.next()) {
        ("first", None, None) => {},
        ("get", Some(ast::Expr::PathExpr(arg)), None) => {
            arg.path()?.as_single_name_ref()?;
        },
        ("get", Some(ast::Expr::Literal(arg)), None)
            if matches!(arg.kind(), ast::LiteralKind::IntNumber(_)) => {},
        _ => return None,
    }
    Some(TextRange::new(
        node.text_range().start(),
        crate::item_span(node)?.start(),
    ))
}

#[must_use]
pub fn indexing(name: &str, range: TextRange, accessors: &[TextRange]) -> Option<Candidate> {
    (name == "clippy::indexing_slicing"
        && accessors
            .iter()
            .any(|accessor| accessor.contains_range(range)))
    .then(|| unfulfilled(range))
}

#[must_use]
pub fn unfulfilled(range: TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "this lint expectation is unfulfilled",
    }
}

#[cfg(test)]
#[path = "tests/unfulfilled_lint_expectations.rs"]
mod tests;

//! Check equivalence of written owned sort keys in one closure scope.
use ra_ap_hir::{AsAssocItem, AssocItemContainer};
use ra_ap_syntax::{AstNode, SourceFile, SyntaxKind, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    answer::node,
    definition::builtin_trait_method,
    extraction::{Sema, ungroup},
};

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let method = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    if !method.module(db).krate(db).is_builtin(db)
        || !method.as_assoc_item(db).is_some_and(|item| {
            matches!(item.container(db), AssocItemContainer::Impl(owner)
                if owner.trait_(db).is_none() && owner.self_ty(db).is_slice())
        })
    {
        return Ok(Answer::Holds(false));
    }
    let closure = call.arg_list().and_then(|args| args.args().next());
    let Some(ast::Expr::ClosureExpr(closure)) = closure else {
        return Ok(Answer::Holds(false));
    };
    let params = closure.param_list().ok_or(Reason::NoNode)?;
    let mut patterns = params.params().map(|param| param.pat());
    let (Some(Some(left)), Some(Some(right)), None) =
        (patterns.next(), patterns.next(), patterns.next())
    else {
        return Ok(Answer::Holds(false));
    };
    let direct = matches!(left, ast::Pat::IdentPat(_));
    let (Some((left_shape, left_names)), Some((right_shape, right_names))) =
        (bindings(&left), bindings(&right))
    else {
        return Ok(Answer::Holds(false));
    };
    if left_shape != right_shape || left_names.is_empty() {
        return Ok(Answer::Holds(false));
    }
    let Some(ast::Expr::MethodCallExpr(compare)) = closure.body() else {
        return Ok(Answer::Holds(false));
    };
    let cmp = sema
        .resolve_method_call(&compare)
        .ok_or(Reason::Unresolved)?;
    if !builtin_trait_method(db, cmp, "cmp::Ord") {
        return Ok(Answer::Holds(false));
    }
    let receiver = compare.receiver().and_then(ungroup).ok_or(Reason::NoNode)?;
    let argument = compare
        .arg_list()
        .and_then(|args| args.args().next())
        .and_then(ungroup)
        .ok_or(Reason::NoNode)?;
    if left_names.iter().zip(&right_names).any(|(a, b)| {
        receiver.syntax().text() == a.as_str() && argument.syntax().text() == b.as_str()
    }) {
        let ty = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
        return Ok(Answer::Holds(if direct {
            ty.original.strip_references().is_int_or_uint()
        } else {
            ty.original
                .as_reference()
                .is_some_and(|(inner, _)| inner.is_copy(db))
        }));
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only recognized comparator arguments identify the second key"
    )]
    let rhs = match argument {
        ast::Expr::RefExpr(borrow) => borrow.expr().and_then(ungroup).ok_or(Reason::NoNode)?,
        _ => return Ok(Answer::Holds(false)),
    };
    for expression in [&receiver, &rhs] {
        let ty = sema.type_of_expr(expression).ok_or(Reason::UnknownType)?;
        let owned_string =
            matches!(
                expression,
                ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_)
            ) && crate::collection_use::standard(sema, &ty.original, &["string::String"]);
        if !ty.original.is_int_or_uint() && !owned_string {
            return Ok(Answer::Holds(false));
        }
    }
    let left_key = key(&receiver, &left_names, &right_names);
    let right_key = key(&rhs, &right_names, &left_names);
    let forward = left_key
        .zip(right_key)
        .is_some_and(|(left, right)| left == right);
    let reverse = !forward
        && key(&receiver, &right_names, &left_names)
            .zip(key(&rhs, &left_names, &right_names))
            .is_some_and(|(left, right)| left == right);
    Ok(Answer::Holds(forward || reverse))
}

#[derive(PartialEq, Eq)]
enum Part {
    Parameter(usize),
    Token(SyntaxKind, String),
}

// Keep field labels, wildcards and delimiters in the shape. Only binding names
// may vary, and each use in the comparator must map to the same position.
fn bindings(pattern: &ast::Pat) -> Option<(Vec<Part>, Vec<String>)> {
    let mut names = Vec::new();
    let mut shape = Vec::new();
    for node in pattern.syntax().descendants().filter_map(ast::Pat::cast) {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Unsupported binding shapes cannot be compared by key"
        )]
        match node {
            ast::Pat::IdentPat(binding) if binding.pat().is_none() => {},
            ast::Pat::TuplePat(_)
            | ast::Pat::TupleStructPat(_)
            | ast::Pat::RecordPat(_)
            | ast::Pat::RefPat(_)
            | ast::Pat::SlicePat(_)
            | ast::Pat::WildcardPat(_) => {},
            _ => return None,
        }
    }
    for token in pattern
        .syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
    {
        if let Some(binding) = token
            .parent()
            .and_then(ast::Name::cast)
            .and_then(|name| name.syntax().parent())
            .and_then(ast::IdentPat::cast)
        {
            if binding
                .syntax()
                .parent()
                .and_then(ast::RecordPatField::cast)
                .is_some_and(|field| field.name_ref().is_none())
            {
                return None;
            }
            shape.push(Part::Parameter(names.len()));
            names.push(token.text().to_owned());
        } else {
            shape.push(Part::Token(token.kind(), token.text().to_owned()));
        }
    }
    Some((shape, names))
}

fn key(expression: &ast::Expr, parameter: &[String], other: &[String]) -> Option<Vec<Part>> {
    let mut uses_parameter = false;
    for expr in expression
        .syntax()
        .descendants()
        .filter_map(ast::Expr::cast)
    {
        if !matches!(
            expr,
            ast::Expr::PathExpr(_)
                | ast::Expr::FieldExpr(_)
                | ast::Expr::Literal(_)
                | ast::Expr::ParenExpr(_)
                | ast::Expr::PrefixExpr(_)
                | ast::Expr::BinExpr(_)
                | ast::Expr::MethodCallExpr(_)
                | ast::Expr::CallExpr(_)
        ) {
            return None;
        }
    }
    let mut parts = Vec::new();
    for token in expression
        .syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
    {
        let local = token
            .parent_ancestors()
            .find_map(ast::PathExpr::cast)
            .and_then(|path| path.path())
            .and_then(|path| path.as_single_name_ref())
            .is_some_and(|name| name.syntax().text_range() == token.text_range());
        if local && other.iter().any(|name| name == token.text()) {
            return None;
        }
        if local && let Some(index) = parameter.iter().position(|name| name == token.text()) {
            uses_parameter = true;
            parts.push(Part::Parameter(index));
        } else {
            parts.push(Part::Token(token.kind(), token.text().to_owned()));
        }
    }
    uses_parameter.then_some(parts)
}

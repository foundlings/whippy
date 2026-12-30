//! Check equivalence of written owned sort keys in one closure scope.
use ra_ap_hir::{AsAssocItem, AssocItemContainer};
use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxKind, ast,
    ast::{HasArgList, HasName},
};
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
    let mut names = params.params().map(|param| {
        let ast::Pat::IdentPat(pattern) = param.pat()? else {
            return None;
        };
        pattern.name()
    });
    let (Some(Some(left)), Some(Some(right)), None) = (names.next(), names.next(), names.next())
    else {
        return Ok(Answer::Holds(false));
    };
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
    let left_name = left.text();
    let right_name = right.text();
    if receiver.syntax().text() == &*left_name && argument.syntax().text() == &*right_name {
        let ty = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
        return Ok(Answer::Holds(
            ty.original.strip_references().is_int_or_uint(),
        ));
    }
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
    let left_key = key(&receiver, &left_name, &right_name);
    let right_key = key(&rhs, &right_name, &left_name);
    let forward = left_key
        .zip(right_key)
        .is_some_and(|(left, right)| left == right);
    let reverse = !forward
        && key(&receiver, &right_name, &left_name)
            .zip(key(&rhs, &left_name, &right_name))
            .is_some_and(|(left, right)| left == right);
    Ok(Answer::Holds(forward || reverse))
}

#[derive(PartialEq, Eq)]
enum Part {
    Parameter,
    Token(SyntaxKind, String),
}

fn key(expression: &ast::Expr, parameter: &str, other: &str) -> Option<Vec<Part>> {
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
        .filter_map(|element| element.into_token())
        .filter(|token| !token.kind().is_trivia())
    {
        let local = token
            .parent_ancestors()
            .find_map(ast::PathExpr::cast)
            .and_then(|path| path.path())
            .and_then(|path| path.as_single_name_ref())
            .is_some_and(|name| name.syntax().text_range() == token.text_range());
        if local && token.text() == other {
            return None;
        }
        if local && token.text() == parameter {
            uses_parameter = true;
            parts.push(Part::Parameter);
        } else {
            parts.push(Part::Token(token.kind(), token.text().to_owned()));
        }
    }
    uses_parameter.then_some(parts)
}

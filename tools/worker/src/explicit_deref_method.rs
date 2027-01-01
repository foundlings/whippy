use crate::{definition, extraction::Sema};
use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

fn standard(sema: &Sema<'_>, function: ra_ap_hir::Function) -> bool {
    match function.name(sema.db).as_str() {
        "deref" => definition::builtin_trait_method(sema.db, function, "ops::deref::Deref"),
        "deref_mut" => definition::builtin_trait_method(sema.db, function, "ops::deref::DerefMut"),
        _ => false,
    }
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = crate::macro_operand::written_operand(sema, source, span, Some)
        .or_else(|| macro_method(sema, source, span))
        .ok_or(Reason::NoNode)?;
    for implementation in source
        .syntax()
        .token_at_offset(span.start.into())
        .right_biased()
        .ok_or(Reason::NoNode)?
        .parent_ancestors()
        .filter_map(ast::Impl::cast)
    {
        if let Some(trait_) = sema
            .to_def(&implementation)
            .ok_or(Reason::Unresolved)?
            .trait_(sema.db)
            && matches!(
                definition::builtin_path(sema.db, ModuleDef::Trait(trait_)).as_deref(),
                Some("ops::deref::Deref" | "ops::deref::DerefMut")
            )
        {
            return Ok(Answer::DerefMethod(None));
        }
    }
    let (function, arg) = match &expression {
        ast::Expr::MethodCallExpr(call) => (
            sema.resolve_method_call(call).ok_or(Reason::Unresolved)?,
            call.receiver().ok_or(Reason::NoNode)?,
        ),
        ast::Expr::CallExpr(call) => {
            let Some(ast::Expr::PathExpr(path)) = call.expr() else {
                return Err(Reason::NoNode);
            };
            // Clippy checks the trait item itself for qualified calls. A
            // concrete implementation can have a distinct definition.
            let Some(owner) = path.path().and_then(|p| p.qualifier()) else {
                return Ok(Answer::DerefMethod(None));
            };
            if owner.segments().any(|s| s.type_anchor().is_some())
                || !matches!(
                    sema.resolve_path(&owner),
                    Some(PathResolution::Def(ModuleDef::Trait(_)))
                )
            {
                return Ok(Answer::DerefMethod(None));
            }
            let PathResolution::Def(ModuleDef::Function(function)) = sema
                .resolve_path(&path.path().ok_or(Reason::NoNode)?)
                .ok_or(Reason::Unresolved)?
            else {
                return Ok(Answer::DerefMethod(None));
            };
            (
                function,
                call.arg_list()
                    .and_then(|l| l.args().next())
                    .ok_or(Reason::NoNode)?,
            )
        },
        _ => return Err(Reason::NoNode),
    };
    if !standard(sema, function) {
        return Ok(Answer::DerefMethod(None));
    }
    let mut proof = adjustment(sema, &arg, &expression)?;
    if let ast::Expr::MethodCallExpr(inner) = &arg
        && inner
            .name_ref()
            .is_some_and(|n| matches!(n.text(), "deref" | "deref_mut"))
    {
        if !standard(
            sema,
            sema.resolve_method_call(inner).ok_or(Reason::Unresolved)?,
        ) {
            return Ok(Answer::DerefMethod(None));
        }
        let mut nested = adjustment(sema, &inner.receiver().ok_or(Reason::NoNode)?, &arg)?;
        nested.changes += proof.changes;
        proof = nested;
    }
    Ok(Answer::DerefMethod(Some(proof)))
}
fn adjustment(
    sema: &crate::extraction::Sema<'_>,
    operand: &ast::Expr,
    result: &ast::Expr,
) -> Result<whippy_evidence::DerefAdjustment, Reason> {
    let input = sema
        .type_of_expr(operand)
        .ok_or(Reason::UnknownType)?
        .original;
    let output = sema
        .type_of_expr(result)
        .ok_or(Reason::UnknownType)?
        .original;
    if input.contains_unknown() || output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let (target, _) = output.as_reference().ok_or(Reason::UnknownType)?;
    let changed = input.as_reference().is_none_or(|(src, _)| src != target);
    let mut references = 0u32;
    let mut ty = input;
    let mutable = ty.is_mutable_reference();
    while let Some((inner, _)) = ty.as_reference() {
        references += 1;
        ty = inner;
    }
    Ok(whippy_evidence::DerefAdjustment {
        references,
        changes: u32::from(changed),
        mutable,
    })
}
/// Follow the written method name through declarative expansion, accepting
/// only a call that maps back to exactly the requested argument.
fn macro_method(
    sema: &crate::extraction::Sema<'_>,
    source: &ra_ap_syntax::SourceFile,
    span: whippy_evidence::Span,
) -> Option<ra_ap_syntax::ast::Expr> {
    use ra_ap_syntax::{AstNode, TextRange, ast};
    let range = TextRange::new(span.start.into(), span.end.into());
    let file = sema.original_range(source.syntax()).file_id;
    if !source.syntax().text_range().contains_range(range) {
        return None;
    }
    let tree = source
        .syntax()
        .covering_element(range)
        .ancestors()
        .find_map(ast::TokenTree::cast)?;
    let name = tree
        .syntax()
        .children_with_tokens()
        .filter_map(|e| e.into_token())
        .find(|t| {
            range.contains_range(t.text_range()) && matches!(t.text(), "deref" | "deref_mut")
        })?;
    for token in sema.descend_into_macros_exact(name).into_iter().take(64) {
        let Some(call) = token
            .parent()
            .and_then(|n| n.parent())
            .and_then(ast::MethodCallExpr::cast)
        else {
            continue;
        };
        if sema
            .original_range_opt(call.syntax())
            .is_some_and(|loc| loc.file_id == file && loc.range == range)
        {
            return Some(ast::Expr::MethodCallExpr(call));
        }
    }
    None
}

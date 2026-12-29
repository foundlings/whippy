//! Resolve calls from the written initializer of the standard thread-local macro.
use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, TextRange, ast};
use whippy_evidence::{Answer, Definition, Origin, Reason, Span};

pub fn calls(
    sema: &Semantics<'_, RootDatabase>,
    listed: &crate::listed::Listed,
    source: &SourceFile,
    invocation: Span,
    initializer: Span,
) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MacroCall>(source, invocation).ok_or(Reason::NoNode)?;
    if !matches!(crate::expansion::named(sema, &call, listed),
        Some(Definition::Macro { origin: Origin::Builtin, path, .. }) if path.ends_with("::thread_local"))
    {
        return Err(Reason::Unresolved);
    }
    let file = sema
        .original_range_opt(call.syntax())
        .ok_or(Reason::Unresolved)?
        .file_id;
    let written = TextRange::new(initializer.start.into(), initializer.end.into());
    let token = call
        .syntax()
        .token_at_offset(written.start())
        .right_biased()
        .ok_or(Reason::NoNode)?;
    for token in sema.descend_into_macros_exact(token).into_iter().take(128) {
        for expression in token.parent_ancestors().filter_map(ast::Expr::cast) {
            if sema
                .original_range_opt(expression.syntax())
                .is_some_and(|range| range.file_id == file && range.range == written)
            {
                return const_calls(sema, &expression).map(Answer::Holds);
            }
        }
    }
    Err(Reason::Unresolved)
}

fn const_calls(sema: &Semantics<'_, RootDatabase>, expression: &ast::Expr) -> Result<bool, Reason> {
    for (index, node) in expression.syntax().descendants().enumerate() {
        if index >= 512 {
            return Err(Reason::Unresolved);
        }
        let function = if let Some(call) = ast::CallExpr::cast(node.clone()) {
            let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
                return Err(Reason::Unresolved);
            };
            match callee.path().and_then(|path| sema.resolve_path(&path)) {
                Some(PathResolution::Def(ModuleDef::Function(function))) => function,
                Some(PathResolution::Def(ModuleDef::Adt(_) | ModuleDef::EnumVariant(_))) => {
                    continue;
                },
                _ => return Err(Reason::Unresolved),
            }
        } else if let Some(call) = ast::MethodCallExpr::cast(node) {
            sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?
        } else {
            continue;
        };
        if !function.is_const(sema.db) {
            return Ok(false);
        }
    }
    Ok(true)
}

use ra_ap_syntax::ast::HasArgList;
use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Reason;

/// Confirm the sole argument to a plain format call is a zero-argument function
/// call whose resolved result is the standard String type.
pub fn accepts(sema: &Semantics<'_, RootDatabase>, call: &ast::MacroCall) -> Result<bool, Reason> {
    let mut current = call.syntax().parent().ok_or(Reason::NoNode)?;
    while let Some(parent) = current.parent() {
        if ast::ParenExpr::can_cast(parent.kind()) || ast::BlockExpr::can_cast(parent.kind()) {
            current = parent;
            continue;
        }
        if let Some(list) = ast::StmtList::cast(parent.clone())
            && list
                .tail_expr()
                .is_some_and(|expr| expr.syntax() == &current)
        {
            current = parent;
            continue;
        }
        return Ok(false);
    }
    let tree = call.token_tree().ok_or(Reason::NoNode)?;
    let parsed = ast::Expr::parse(
        &format!("k#format_args{}", tree.syntax().text()),
        ra_ap_syntax::Edition::CURRENT,
    );
    if !parsed.errors().is_empty() {
        return Ok(false);
    }
    let ast::Expr::FormatArgsExpr(arguments) = parsed.tree() else {
        return Err(Reason::NoNode);
    };
    let template = arguments.template().ok_or(Reason::NoNode)?;
    if template.syntax().text().to_string() != r#""{}""# {
        return Ok(false);
    }
    let mut operands = arguments.args();
    let value = operands
        .next()
        .and_then(|argument| argument.expr())
        .ok_or(Reason::NoNode)?;
    if operands.next().is_some() {
        return Ok(false);
    }
    let ast::Expr::CallExpr(function_call) = value else {
        return Ok(false);
    };
    let ast::Expr::PathExpr(path_expr) = function_call.expr().ok_or(Reason::NoNode)? else {
        return Ok(false);
    };
    let path = path_expr.path().ok_or(Reason::NoNode)?;
    if path.as_single_name_ref().is_none()
        || function_call
            .arg_list()
            .ok_or(Reason::NoNode)?
            .args()
            .next()
            .is_some()
    {
        return Ok(false);
    }
    let scope = sema.scope(call.syntax()).ok_or(Reason::Unresolved)?;
    let Some(PathResolution::Def(ModuleDef::Function(function))) = scope.speculative_resolve(&path)
    else {
        return Ok(false);
    };
    let ty = function.ret_type(sema.db);
    let Some(adt) = ty.as_adt() else {
        return Ok(false);
    };
    Ok(
        crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
            == Some("string::String"),
    )
}

use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
use whippy_evidence::Reason;

/// Whether a standard vector invocation is immediately consumed as an iterable
/// or as the receiver of a zero-argument `iter` call.
pub fn accepts(sema: &Semantics<'_, RootDatabase>, call: &ast::MacroCall) -> Result<bool, Reason> {
    let item = sema.resolve_macro_call(call).ok_or(Reason::Unresolved)?;
    if item.name(sema.db).as_str() != "vec"
        || !item.module(sema.db).krate(sema.db).is_builtin(sema.db)
    {
        return Ok(false);
    }
    let macro_expr = call
        .syntax()
        .parent()
        .and_then(ast::MacroExpr::cast)
        .ok_or(Reason::NoNode)?;
    let mut expression = ast::Expr::MacroExpr(macro_expr);
    while let Some(parent) = expression.syntax().parent()
        && let Some(paren) = ast::ParenExpr::cast(parent)
    {
        expression = ast::Expr::ParenExpr(paren);
    }
    let info = sema.type_of_expr(&expression).ok_or(Reason::UnknownType)?;
    let ty = info.original;
    let Some(vector) = ty.as_adt() else {
        return Ok(false);
    };
    if vector.name(sema.db).as_str() != "Vec"
        || !vector.module(sema.db).krate(sema.db).is_builtin(sema.db)
    {
        return Ok(false);
    }
    let Some(parent) = expression.syntax().parent() else {
        return Ok(false);
    };
    if let Some(loop_expr) = ast::ForExpr::cast(parent.clone()) {
        return Ok(loop_expr.iterable().is_some_and(|iterable| {
            iterable
                .syntax()
                .text_range()
                .contains_range(expression.syntax().text_range())
        }));
    }
    let Some(method) = ast::MethodCallExpr::cast(parent) else {
        return Ok(false);
    };
    if method.name_ref().is_none_or(|name| name.text() != "iter")
        || method
            .arg_list()
            .is_none_or(|arguments| arguments.args().next().is_some())
    {
        return Ok(false);
    }
    Ok(method.receiver().is_some_and(|receiver| {
        receiver
            .syntax()
            .text_range()
            .contains_range(expression.syntax().text_range())
    }))
}

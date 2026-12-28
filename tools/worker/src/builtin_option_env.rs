use crate::extraction::{self, Container, Sema};
use ra_ap_hir::MacroKind;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

fn check(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<bool> {
    let ast::Expr::MacroExpr(expr) = extraction::ungroup(call.receiver()?)? else {
        return None;
    };
    let invocation = expr.macro_call()?;
    let item =
        crate::macro_scope::visible(sema, &invocation, sema.resolve_macro_call(&invocation)?)?;
    Some(
        matches!(item.kind(sema.db), MacroKind::DeclarativeBuiltIn)
            && item.module(sema.db).krate(sema.db).is_builtin(sema.db)
            && item.name(sema.db).as_str() == "option_env"
            && extraction::container(sema, call) == Some(Container::Option),
    )
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    Ok(Answer::Holds(
        check(sema, &extraction::call(source, span)?) == Some(true),
    ))
}

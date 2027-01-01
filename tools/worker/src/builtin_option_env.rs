use crate::extraction::{self, Container, Sema};
use ra_ap_hir::MacroKind;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub(crate) fn check(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<bool> {
    let ast::Expr::MacroExpr(expr) = extraction::ungroup(call.receiver()?)? else {
        return None;
    };
    let invocation = expr.macro_call()?;
    let item =
        crate::macro_scope::visible(sema, &invocation, sema.resolve_macro_call(&invocation)?)?;
    let direct_name = invocation.path()?.as_single_name_ref()?.text() == "option_env";
    let name_matches = item.name(sema.db).as_str() == "option_env";
    let defining_crate = item.module(sema.db).krate(sema.db);
    let supported = match item.kind(sema.db) {
        MacroKind::DeclarativeBuiltIn => defining_crate.is_builtin(sema.db),
        MacroKind::Declarative => defining_crate == sema.scope(invocation.syntax())?.krate(),
        MacroKind::Derive
        | MacroKind::DeriveBuiltIn
        | MacroKind::Attr
        | MacroKind::AttrBuiltIn
        | MacroKind::ProcMacro => false,
    };
    Some(
        direct_name
            && name_matches
            && supported
            && extraction::container(sema, call) == Some(Container::Option),
    )
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let method = extraction::call(source, span)?;
    check(sema, &method)
        .map(Answer::Holds)
        .ok_or(Reason::Unresolved)
}

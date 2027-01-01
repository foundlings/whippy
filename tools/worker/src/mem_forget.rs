use ra_ap_hir::{LangItem, Trait};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, DropKind, Reason, Span};

use crate::{extraction::Sema, standard_item};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    if !matches!(
        standard_item::of(
            sema,
            source,
            span,
            whippy_evidence::StandardItem::MemoryForget
        )?,
        Answer::Holds(true)
    ) {
        return Ok(Answer::ForgottenValue(None));
    }
    let call = crate::answer::node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let argument = call
        .arg_list()
        .and_then(|arguments| arguments.args().next())
        .ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&argument)
        .ok_or(Reason::UnknownType)?
        .original;
    if !crate::needs_drop::of_type(sema, &ty)? {
        return Ok(Answer::ForgottenValue(None));
    }
    let scope = sema.scope(argument.syntax()).ok_or(Reason::Unresolved)?;
    let drop = Trait::lang(sema.db, scope.krate(), LangItem::Drop).ok_or(Reason::Unresolved)?;
    let kind = if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    } else if ty.impls_trait(sema.db, drop, &[]) {
        DropKind::Direct
    } else {
        DropKind::Fields
    };
    Ok(Answer::ForgottenValue(Some(kind)))
}

use ra_ap_hir::{LangItem, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

/// Return the known byte size for a written parameter type that implements Copy.
pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let written = crate::answer::node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let parameter = written
        .syntax()
        .ancestors()
        .find_map(ast::Param::cast)
        .ok_or(Reason::NoNode)?;
    if matches!(written, ast::Type::RefType(_)) {
        return Ok(Answer::Sizes(Vec::new()));
    }
    let function = parameter
        .syntax()
        .ancestors()
        .find_map(ast::Fn::cast)
        .ok_or(Reason::NoNode)?;
    let index = function
        .param_list()
        .ok_or(Reason::NoNode)?
        .params()
        .position(|candidate| candidate.syntax() == parameter.syntax())
        .ok_or(Reason::Unresolved)?;
    let function = sema.to_def(&function).ok_or(Reason::Unresolved)?;
    let parameter = function
        .assoc_fn_params(sema.db)
        .get(index)
        .ok_or(Reason::Unresolved)?;
    let ty = parameter.ty();
    if ty.is_unknown() || ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let copy = Trait::lang(
        sema.db,
        function.module(sema.db).krate(sema.db),
        LangItem::Copy,
    )
    .ok_or(Reason::Unresolved)?;
    if !ty.impls_trait(sema.db, copy, &[]) {
        return Ok(Answer::Sizes(Vec::new()));
    }
    match ty.layout(sema.db) {
        Ok(layout) => Ok(Answer::Sizes(vec![layout.size()])),
        Err(_) => Err(Reason::UnknownLayout),
    }
}

use ra_ap_hir::{DropGlue, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .original;
    of_type(sema, &ty).map(Answer::Holds)
}

pub(crate) fn of_type<'db>(
    sema: &Semantics<'db, RootDatabase>,
    ty: &Type<'db>,
) -> Result<bool, Reason> {
    let db = sema.db;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    match ty.drop_glue(db) {
        DropGlue::None => Ok(false),
        DropGlue::HasDropGlue => Ok(true),
        DropGlue::DependOnParams => Err(Reason::UnknownType),
    }
}

// Allocation alone does not make destruction order significant. Check the
// resolved standard container and all its type arguments, including allocators.
fn ordered<'db>(
    sema: &Semantics<'db, RootDatabase>,
    ty: &Type<'db>,
    depth: u8,
) -> Result<bool, Reason> {
    if !of_type(sema, ty)? {
        return Ok(false);
    }
    let Some(adt) = ty.as_adt() else {
        return Ok(true);
    };
    if !adt.module(sema.db).krate(sema.db).is_builtin(sema.db)
        || !matches!(
            adt.name(sema.db).as_str(),
            "String"
                | "Vec"
                | "Box"
                | "HashMap"
                | "HashSet"
                | "BTreeMap"
                | "BTreeSet"
                | "Rc"
                | "Arc"
                | "Weak"
                | "CString"
        )
    {
        return Ok(true);
    }
    let next = depth.checked_sub(1).ok_or(Reason::UnknownType)?;
    for arg in ty.type_arguments() {
        if ordered(sema, &arg, next)? {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn pattern(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let pat = node::<ast::Pat>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema.type_of_pat(&pat).ok_or(Reason::UnknownType)?.original;
    ordered(sema, &ty, 32).map(Answer::Holds)
}

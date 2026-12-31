//! Resolve the standard integer types on both sides of a bit-width calculation.
use crate::{answer::node, extraction::Sema};
use ra_ap_hir::{AsAssocItem, AssocItemContainer, ModuleDef, PathResolution, Type};
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

fn integer_shape(sema: &Sema<'_>, ty: &Type<'_>) -> bool {
    ty.is_int_or_uint()
        || ty.as_adt().is_some_and(|adt| {
            crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
                == Some("num::nonzero::NonZero")
                && ty
                    .type_arguments()
                    .next()
                    .is_some_and(|inner| inner.is_int_or_uint())
        })
}

fn bits_owner<'db>(sema: &Sema<'db>, path: &ast::Path) -> Result<Option<Type<'db>>, Reason> {
    let resolution = sema.resolve_path(path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::Const(item)) = resolution else {
        return Ok(None);
    };
    if !item.module(sema.db).krate(sema.db).is_builtin(sema.db) {
        return Ok(None);
    }
    let Some(assoc) = item.as_assoc_item(sema.db) else {
        return Ok(None);
    };
    let AssocItemContainer::Impl(owner) = assoc.container(sema.db) else {
        return Ok(None);
    };
    Ok(owner
        .trait_(sema.db)
        .is_none()
        .then(|| owner.self_ty(sema.db)))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WidthRelation {
    Matching,
    Mismatched,
    Unsupported,
}

fn relation(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<WidthRelation, Reason> {
    let binary = node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let (Some(ast::Expr::PathExpr(bits)), Some(ast::Expr::MethodCallExpr(zeros))) =
        (binary.lhs(), binary.rhs())
    else {
        return Ok(WidthRelation::Unsupported);
    };
    let path = bits.path().ok_or(Reason::NoNode)?;
    let Some(left) = bits_owner(sema, &path)? else {
        return Ok(WidthRelation::Unsupported);
    };
    let receiver = zeros.receiver().ok_or(Reason::NoNode)?;
    let right = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    let method = sema.resolve_method_call(&zeros).ok_or(Reason::Unresolved)?;
    let matching_owner =
        crate::string_facts::inherent_type(sema.db, method).as_ref() == Some(&right);
    if !matching_owner || !integer_shape(sema, &left) || !integer_shape(sema, &right) {
        return Ok(WidthRelation::Unsupported);
    }
    Ok(if left == right {
        WidthRelation::Matching
    } else {
        WidthRelation::Mismatched
    })
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    Ok(Answer::Holds(matches!(
        relation(sema, source, span)?,
        WidthRelation::Mismatched
    )))
}

pub(crate) fn manual(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    Ok(Answer::Holds(matches!(
        relation(sema, source, span)?,
        WidthRelation::Matching
    )))
}

//! Resolve a direct standard Mutex constructor and classify its primitive payload.
use ra_ap_hir::{AsAssocItem, AssocItemContainer, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, MutexAtomicType, Reason, Span};

use crate::answer::node;

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return Ok(Answer::MutexAtomicType(None));
    };
    let Some(path) = callee.path() else {
        return Err(Reason::Unresolved);
    };
    let Some(PathResolution::Def(ModuleDef::Function(function))) = sema.resolve_path(&path) else {
        return Ok(Answer::MutexAtomicType(None));
    };
    let Some(item) = function.as_assoc_item(sema.db) else {
        return Ok(Answer::MutexAtomicType(None));
    };
    let AssocItemContainer::Impl(owner) = item.container(sema.db) else {
        return Ok(Answer::MutexAtomicType(None));
    };
    if owner.trait_(sema.db).is_some()
        || !crate::collection_use::standard(
            sema,
            &owner.self_ty(sema.db),
            &[
                "sync::poison::mutex::Mutex",
                "sync::Mutex",
                "sync::mutex::Mutex",
            ],
        )
    {
        return Ok(Answer::MutexAtomicType(None));
    }
    let result = sema
        .type_of_expr(&ast::Expr::CallExpr(call))
        .ok_or(Reason::UnknownType)?
        .original;
    let ty = result.type_arguments().next().ok_or(Reason::UnknownType)?;
    let atomic = if ty.is_bool() {
        Some(MutexAtomicType::Bool)
    } else if let Some((_pointee, mutability)) = ty.as_raw_ptr() {
        (mutability == ra_ap_hir::Mutability::Mut).then_some(MutexAtomicType::Pointer)
    } else {
        ty.as_builtin()
            .and_then(|primitive| match primitive.name().as_str() {
                "usize" => Some(MutexAtomicType::Usize),
                "isize" => Some(MutexAtomicType::Isize),
                "u8" => Some(MutexAtomicType::U8),
                "u16" => Some(MutexAtomicType::U16),
                "u32" => Some(MutexAtomicType::U32),
                "u64" => Some(MutexAtomicType::U64),
                "i8" => Some(MutexAtomicType::I8),
                "i16" => Some(MutexAtomicType::I16),
                "i32" => Some(MutexAtomicType::I32),
                "i64" => Some(MutexAtomicType::I64),
                _ => None,
            })
    };
    Ok(Answer::MutexAtomicType(atomic))
}

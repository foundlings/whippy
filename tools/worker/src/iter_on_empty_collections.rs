//! Resolve empty iterator calls against written source and standard library definitions.
use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Origin, Reason, Span};

pub fn of(
    sema: &crate::extraction::Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression =
        crate::macro_operand::written_operand(sema, source, span, Some).ok_or(Reason::NoNode)?;
    let ast::Expr::MethodCallExpr(call) = expression else {
        return Ok(Answer::Holds(false));
    };
    let Some(name) = call.name_ref() else {
        return Ok(Answer::Holds(false));
    };
    if !matches!(name.text(), "iter" | "iter_mut" | "into_iter") {
        return Ok(Answer::Holds(false));
    }
    let Some(implementation) = sema.resolve_method_call(&call) else {
        return Err(Reason::Unresolved);
    };
    let krate = implementation.module(sema.db).krate(sema.db);
    if crate::definition::origin(sema.db, krate) != Origin::Builtin {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let is_empty_array = matches!(&receiver, ast::Expr::ArrayExpr(array) if matches!(array.kind(),ast::ArrayExprKind::ElementList(items) if items.clone().count()==0));
    let is_none = if let ast::Expr::PathExpr(path) = &receiver {
        matches!(sema.resolve_path(&path.path().ok_or(Reason::NoNode)?), Some(PathResolution::Def(ModuleDef::EnumVariant(variant))) if variant.name(sema.db).as_str() == "None" && variant.parent_enum(sema.db).module(sema.db).krate(sema.db).is_builtin(sema.db))
    } else {
        false
    };
    Ok(Answer::Holds(is_empty_array || is_none))
}

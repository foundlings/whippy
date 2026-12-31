use ra_ap_hir::{
    AssocItemContainer, AsAssocItem, LangItem, ModuleDef, PathResolution, Semantics, Trait,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let assignment = crate::answer::node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let ast::BinaryOp::Assignment { op: None } = assignment.op_kind().ok_or(Reason::NoNode)?
    else {
        return Err(Reason::NoNode);
    };
    let target = assignment.lhs().ok_or(Reason::NoNode)?;
    let ast::Expr::BinExpr(operation) = assignment.rhs().ok_or(Reason::NoNode)? else {
        return Err(Reason::NoNode);
    };
    if operation.op_kind() != Some(ast::BinaryOp::ArithOp(ast::ArithOp::Add)) {
        return Err(Reason::NoNode);
    }
    let ast::Expr::PathExpr(target_path) = &target else {
        return Err(Reason::NoNode);
    };
    let target_path = target_path.path().ok_or(Reason::NoNode)?;
    let Some(PathResolution::Local(target_local)) = sema.resolve_path(&target_path) else {
        return Err(Reason::Unresolved);
    };
    let left = operation.lhs().ok_or(Reason::NoNode)?;
    let ast::Expr::PathExpr(left_path) = left else {
        return Err(Reason::NoNode);
    };
    let left_path = left_path.path().ok_or(Reason::NoNode)?;
    if sema.resolve_path(&left_path) != Some(PathResolution::Local(target_local)) {
        return Ok(Answer::Holds(false));
    }
    let occurrences = operation
        .syntax()
        .descendants()
        .filter_map(ast::PathExpr::cast)
        .filter_map(|path| path.path())
        .filter(|path| sema.resolve_path(path) == Some(PathResolution::Local(target_local)))
        .count();
    if occurrences != 1 {
        return Ok(Answer::Holds(false));
    }

    let target_type = sema.type_of_expr(&target).ok_or(Reason::UnknownType)?.original;
    let rhs = operation.rhs().ok_or(Reason::NoNode)?;
    let rhs_type = sema.type_of_expr(&rhs).ok_or(Reason::UnknownType)?.original;
    let result_type = sema
        .type_of_expr(&ast::Expr::BinExpr(operation.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    if target_type.contains_unknown()
        || rhs_type.contains_unknown()
        || result_type.contains_unknown()
    {
        return Err(Reason::UnknownType);
    }
    if target_type != result_type {
        return Ok(Answer::Holds(false));
    }
    let Some(adt) = target_type.as_adt() else {
        return Err(Reason::UnknownType);
    };
    let Some(path) = crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)) else {
        return Ok(Answer::Holds(false));
    };
    if !matches!(
        path.as_str(),
        "string::String" | "borrow::Cow" | "num::wrapping::Wrapping"
    ) {
        return Ok(Answer::Holds(false));
    }

    let function = sema.resolve_bin_expr(&operation).ok_or(Reason::Unresolved)?;
    let Some(item) = function.as_assoc_item(sema.db) else {
        return Ok(Answer::Holds(false));
    };
    let trait_ = match item.container(sema.db) {
        AssocItemContainer::Impl(implementation) => implementation.trait_(sema.db),
        AssocItemContainer::Trait(trait_) => Some(trait_),
    };
    let expected = Trait::lang(
        sema.db,
        function.module(sema.db).krate(sema.db),
        LangItem::Add,
    );
    let assign_trait = Trait::lang(
        sema.db,
        function.module(sema.db).krate(sema.db),
        LangItem::AddAssign,
    );
    let has_assignment = assign_trait
        .is_some_and(|trait_| target_type.impls_trait(sema.db, trait_, &[rhs_type]));
    Ok(Answer::Holds(trait_.is_some() && trait_ == expected && has_assignment))
}

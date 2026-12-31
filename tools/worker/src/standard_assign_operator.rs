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
    let ast::BinaryOp::Assignment { op: None } = assignment.op_kind().ok_or(Reason::NoNode)? else {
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

    let target_type = sema
        .type_of_expr(&target)
        .ok_or(Reason::UnknownType)?
        .original;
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
    let Some(adt) = target_type.as_adt() else {
        return Err(Reason::UnknownType);
    };
    let Some(path) = crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)) else {
        return Ok(Answer::Holds(false));
    };
    // Equality includes inference regions. A written static lifetime and
    // the inferred result of Cow addition may have different region IDs.
    if target_type != result_type
        && !(path == "borrow::Cow" && is_standard_cow_str(sema, &result_type))
    {
        return Ok(Answer::Holds(false));
    }
    let supported_rhs = match path.as_str() {
        "string::String" => rhs_type
            .as_reference_inner()
            .is_some_and(|inner| !rhs_type.is_mutable_reference() && inner.is_str()),
        "borrow::Cow" => {
            is_standard_cow_str(sema, &target_type) && is_standard_cow_str(sema, &rhs_type)
        },
        "num::wrapping::Wrapping" => {
            rhs_type == target_type
                && target_type
                    .type_arguments()
                    .next()
                    .is_some_and(|item| item.is_int_or_uint())
        },
        _ => false,
    };
    if !supported_rhs {
        return Ok(Answer::Holds(false));
    }

    let function = sema
        .resolve_bin_expr(&operation)
        .ok_or(Reason::Unresolved)?;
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
    let has_assignment =
        assign_trait.is_some_and(|trait_| target_type.impls_trait(sema.db, trait_, &[rhs_type]));
    Ok(Answer::Holds(
        trait_.is_some() && trait_ == expected && has_assignment,
    ))
}

fn is_standard_cow_str(sema: &Semantics<'_, RootDatabase>, ty: &ra_ap_hir::Type<'_>) -> bool {
    let Some(adt) = ty.as_adt() else {
        return false;
    };
    let Some(path) = crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)) else {
        return false;
    };
    if path != "borrow::Cow" {
        return false;
    }
    let mut arguments = ty.type_arguments();
    let Some(referent) = arguments.next() else {
        return false;
    };
    referent.is_str() && arguments.next().is_none()
}

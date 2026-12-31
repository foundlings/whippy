use crate::{answer::node, extraction::Sema};
use ra_ap_hir::{AssocItemContainer, AsAssocItem, Impl, LangItem, Trait};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let binary = node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(lang_item) = lang_item(&binary) else {
        return Ok(Answer::Holds(false));
    };
    let (left, right) = (
        binary.lhs().ok_or(Reason::NoNode)?,
        binary.rhs().ok_or(Reason::NoNode)?,
    );
    let ast::Expr::RefExpr(reference) = right else {
        return Ok(Answer::Holds(false));
    };
    if reference.mut_token().is_some() {
        return Ok(Answer::Holds(false));
    }
    let inner = reference.expr().ok_or(Reason::NoNode)?;
    let db = sema.db;
    let left_type = sema
        .type_of_expr(&left)
        .ok_or(Reason::UnknownType)?
        .original;
    let right_type = sema
        .type_of_expr(&inner)
        .ok_or(Reason::UnknownType)?
        .original;
    if left_type.contains_unknown() || right_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let scope = sema.scope(binary.syntax()).ok_or(Reason::Unresolved)?;
    let expected = Trait::lang(db, scope.krate(), lang_item).ok_or(Reason::Unresolved)?;
    let function = sema.resolve_bin_expr(&binary).ok_or(Reason::Unresolved)?;
    let Some(item) = function.as_assoc_item(db) else {
        return Ok(Answer::Holds(false));
    };
    let resolved_trait = match item.container(db) {
        AssocItemContainer::Impl(implementation) => implementation.trait_(db),
        AssocItemContainer::Trait(trait_) => Some(trait_),
    };
    if resolved_trait != Some(expected) || !right_type.is_copy(db) {
        return Ok(Answer::Holds(false));
    }
    if recursive_operator_impl(sema, &binary, expected, left_type.clone(), right_type.clone())? {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(left_type.impls_trait(
        db,
        expected,
        std::slice::from_ref(&right_type),
    )))
}

fn lang_item(binary: &ast::BinExpr) -> Option<LangItem> {
    match binary.op_kind()? {
        ast::BinaryOp::ArithOp(ast::ArithOp::Add) => Some(LangItem::Add),
        ast::BinaryOp::ArithOp(ast::ArithOp::Mul) => Some(LangItem::Mul),
        ast::BinaryOp::ArithOp(ast::ArithOp::BitAnd) => Some(LangItem::BitAnd),
        ast::BinaryOp::ArithOp(_)
        | ast::BinaryOp::CmpOp(_)
        | ast::BinaryOp::LogicOp(_)
        | ast::BinaryOp::Assignment { .. } => None,
    }
}

fn recursive_operator_impl(
    sema: &Sema<'_>,
    binary: &ast::BinExpr,
    expected: Trait,
    left_type: ra_ap_hir::Type<'_>,
    right_type: ra_ap_hir::Type<'_>,
) -> Result<bool, Reason> {
    let Some(function) = binary.syntax().ancestors().find_map(ast::Fn::cast) else {
        return Ok(false);
    };
    let Some(implementation_syntax) = function
        .syntax()
        .parent()
        .and_then(|list| list.parent())
        .and_then(ast::Impl::cast)
    else {
        return Ok(false);
    };
    let implementation: Impl = sema
        .to_def(&implementation_syntax)
        .ok_or(Reason::Unresolved)?;
    let db = sema.db;
    let Some(trait_ref) = implementation.trait_ref(db) else {
        return Ok(false);
    };
    if trait_ref.trait_() != expected {
        return Ok(false);
    }
    let self_type = implementation.self_ty(db);
    let other_type = trait_ref.get_type_argument(1).ok_or(Reason::UnknownType)?;
    if self_type.contains_unknown() || other_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok((self_type == left_type && other_type == right_type)
        || (self_type == right_type && other_type == left_type))
}

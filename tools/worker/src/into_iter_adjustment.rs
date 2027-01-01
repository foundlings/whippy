//! Work around reference trait lookup omitting the referent's declaration block.
use ra_ap_hir::{Adt, AssocItem, Impl, ModuleDef, Mutability, PathResolution, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, ast,
    ast::{HasGenericArgs, HasGenericParams},
};
use whippy_evidence::{Reason, ReceiverAdjustment};

const INTO_ITERATOR: &str = "iter::traits::collect::IntoIterator";

type Sema<'db> = Semantics<'db, RootDatabase>;

fn named_method(db: &RootDatabase, item: AssocItem) -> bool {
    matches!(item, AssocItem::Function(function) if function.name(db).as_str() == "into_iter")
}

pub(crate) fn local(
    sema: &Sema<'_>,
    receiver: &ast::Expr,
    call: &ast::MethodCallExpr,
) -> Result<ReceiverAdjustment, Reason> {
    if call.generic_arg_list().is_some() {
        return Err(Reason::Unresolved);
    }
    let db = sema.db;
    let ast::Expr::PathExpr(path) = receiver else {
        return Err(Reason::Unresolved);
    };
    let Some(PathResolution::Local(local)) = path.path().and_then(|path| sema.resolve_path(&path))
    else {
        return Err(Reason::Unresolved);
    };
    let binding = local.primary_source(db);
    if binding.file().is_macro() {
        return Err(Reason::Unresolved);
    }
    let ty = sema
        .type_of_expr(receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    let reference = ty.as_reference();
    let base = reference.as_ref().map_or(&ty, |(base, _)| base);
    let Some(Adt::Struct(structure)) = base.as_adt() else {
        return Err(Reason::Unresolved);
    };
    let declared = sema.source(structure).ok_or(Reason::Unresolved)?;
    let block = declared.value.syntax().parent().ok_or(Reason::Unresolved)?;
    if ty.contains_unknown()
        || declared.file_id.is_macro()
        || declared.value.generic_param_list().is_some()
        || !ast::StmtList::can_cast(block.kind())
        || !call.syntax().ancestors().any(|ancestor| ancestor == block)
    {
        return Err(Reason::Unresolved);
    }

    let scope = sema.scope(call.syntax()).ok_or(Reason::Unresolved)?;
    let mut standard = None;
    for trait_ in scope.visible_traits().iter().copied().map(Trait::from) {
        if crate::definition::builtin_path(db, ModuleDef::Trait(trait_)).as_deref()
            == Some(INTO_ITERATOR)
        {
            standard = Some(trait_);
            continue;
        }
        if std::iter::once(trait_)
            .chain(trait_.all_supertraits(db))
            .flat_map(|visible| visible.items(db))
            .any(|item| named_method(db, item))
        {
            return Err(Reason::Unresolved);
        }
    }
    let standard = standard.ok_or(Reason::Unresolved)?;
    if base.impls_trait(db, standard, &[]) {
        return Err(Reason::Unresolved);
    }

    let mut preferred = None;
    for implementation in Impl::all_in_module(db, structure.module(db)) {
        if !implementation
            .items(db)
            .into_iter()
            .any(|item| named_method(db, item))
        {
            continue;
        }
        let self_type = implementation.self_ty(db);
        let Some((referent, mutability)) = self_type.as_reference() else {
            if self_type.as_adt() == Some(Adt::Struct(structure)) {
                return Err(Reason::Unresolved);
            }
            continue;
        };
        if referent.as_adt() != Some(Adt::Struct(structure)) {
            continue;
        }
        let source = sema.source(implementation).ok_or(Reason::Unresolved)?;
        if implementation.trait_(db) != Some(standard)
            || implementation.is_negative(db)
            || source.file_id.is_macro()
            || source.value.generic_param_list().is_some()
            || source.value.where_clause().is_some()
            || preferred.replace(mutability).is_some()
        {
            return Err(Reason::Unresolved);
        }
    }

    match (reference.map(|(_, kind)| kind), preferred) {
        (None, Some(Mutability::Shared)) => Ok(ReceiverAdjustment::Borrow),
        (None, Some(Mutability::Mut))
            if binding
                .as_ident_pat()
                .is_some_and(|pat| pat.mut_token().is_some()) =>
        {
            Ok(ReceiverAdjustment::BorrowMut)
        },
        (Some(Mutability::Shared), Some(Mutability::Shared)) => Ok(ReceiverAdjustment::None),
        (Some(Mutability::Mut), Some(Mutability::Shared)) => Ok(ReceiverAdjustment::Reborrow),
        (Some(Mutability::Mut), Some(Mutability::Mut)) => Ok(ReceiverAdjustment::ReborrowMut),
        _ => Err(Reason::Unresolved),
    }
}

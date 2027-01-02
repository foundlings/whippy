use ra_ap_hir::{
    Adt, AsAssocItem, AssocItem, AssocItemContainer, HasSource, LangItem, ModuleDef, Name,
    PathResolution, Semantics, Trait, Type,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, Expr, RangeItem, RangeOp},
};
use whippy_evidence::{
    Answer, Constant, IndexArgument, IndexedCollection, Indexing, RangeEnd, Reason, Span,
};

pub(crate) fn shared_slice(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expr = crate::answer::node::<Expr>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&expr)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(
        !ty.is_mutable_reference()
            && ty
                .as_reference()
                .is_some_and(|(element, _)| element.as_slice().is_some()),
    ))
}

fn collection(db: &RootDatabase, ty: &Type<'_>) -> Option<IndexedCollection> {
    let ty = ty.strip_references();
    if ty.is_str() {
        return Some(IndexedCollection::StringLike);
    }
    if ty.is_array() {
        return Some(IndexedCollection::Array {
            length: ty.as_array(db).map(|(_, length)| length),
        });
    }
    if ty.as_slice().is_some() {
        return Some(IndexedCollection::SliceOrVec);
    }
    let adt = ty.as_adt()?;
    let krate = adt.module(db).krate(db);
    if !krate.is_builtin(db) {
        return None;
    }
    let path = ModuleDef::Adt(adt).canonical_path(db, krate.edition(db));
    match (adt, path.as_deref()) {
        (Adt::Struct(_), Some("vec::Vec")) => Some(IndexedCollection::SliceOrVec),
        (Adt::Struct(_), Some("string::String")) => Some(IndexedCollection::StringLike),
        (Adt::Enum(_), Some("borrow::Cow"))
            if ty.type_arguments().any(|argument| argument.is_str()) =>
        {
            Some(IndexedCollection::StringLike)
        },
        _ => None,
    }
}

fn standard_adt_path(db: &RootDatabase, ty: &Type<'_>) -> Option<String> {
    let adt = ty.as_adt()?;
    let krate = adt.module(db).krate(db);
    krate
        .is_builtin(db)
        .then(|| ModuleDef::Adt(adt).canonical_path(db, krate.edition(db)))
        .flatten()
}

// Preserve the indexed expression's type. Only follow an explicit
// dereference of a reference, never a user-defined Deref implementation.
fn map_receiver_path(sema: &Semantics<'_, RootDatabase>, base: &Expr) -> Option<ast::Path> {
    match base {
        Expr::PathExpr(path) => path.path(),
        Expr::ParenExpr(paren) => {
            let Expr::PrefixExpr(prefix) = paren.expr()? else {
                return None;
            };
            if prefix.op_kind() != Some(ast::UnaryOp::Deref) {
                return None;
            }
            let operand = prefix.expr()?;
            sema.type_of_expr(&operand)?.original.as_reference()?;
            let Expr::PathExpr(path) = operand else {
                return None;
            };
            path.path()
        },
        _ => None,
    }
}

fn map_string_usize_parameter(
    sema: &Semantics<'_, RootDatabase>,
    base: &Expr,
    ty: &Type<'_>,
) -> bool {
    if standard_adt_path(sema.db, ty).as_deref() != Some("collections::hash::map::HashMap") {
        return false;
    }
    let Some(PathResolution::Local(local)) =
        map_receiver_path(sema, base).and_then(|written| sema.resolve_path(&written))
    else {
        return false;
    };
    if !local.is_param(sema.db) {
        return false;
    }
    let mut arguments = ty.type_arguments();
    arguments
        .next()
        .as_ref()
        .and_then(|key| standard_adt_path(sema.db, key))
        .as_deref()
        == Some("string::String")
        && arguments.next().is_some_and(|value| value.is_usize())
}

fn local_with_get(
    sema: &Semantics<'_, RootDatabase>,
    index: &ast::IndexExpr,
    ty: &Type<'_>,
) -> Option<IndexedCollection> {
    // Clippy checks the direct receiver for custom ADTs, without peeling references.
    let adt = ty.as_adt()?;
    let db = sema.db;
    let scope = sema.scope(index.syntax())?;
    let krate = scope.krate();
    if adt.module(db).krate(db) != krate || adt.source(db)?.file_id.is_macro() {
        return None;
    }

    let operator = sema.resolve_index_expr(index)?;
    let AssocItemContainer::Impl(implementation) = operator.as_assoc_item(db)?.container(db) else {
        return None;
    };
    let implemented = implementation.trait_(db)?;
    if implementation.self_ty(db).as_adt() != Some(adt)
        || implementation.source(db)?.file_id.is_macro()
        || operator.source(db)?.file_id.is_macro()
        || ![LangItem::Index, LangItem::IndexMut]
            .into_iter()
            .any(|lang| Trait::lang(db, krate, lang) == Some(implemented))
    {
        return None;
    }

    ty.iterate_path_candidates(
        db,
        &scope,
        &Default::default(),
        Some(&Name::new_root("get")),
        |item| {
            let AssocItem::Function(get) = item else {
                return None;
            };
            let AssocItemContainer::Impl(implementation) = item.container(db) else {
                return None;
            };
            if implementation.trait_(db).is_some()
                || implementation.self_ty(db).as_adt() != Some(adt)
                || implementation.source(db)?.file_id.is_macro()
                || get.source(db)?.file_id.is_macro()
            {
                return None;
            }
            let option @ Adt::Enum(_) = get.ret_type(db).as_adt()? else {
                return None;
            };
            let origin = option.module(db).krate(db);
            (origin.is_builtin(db)
                && ModuleDef::Adt(option)
                    .canonical_path(db, origin.edition(db))
                    .as_deref()
                    == Some("option::Option"))
            .then_some(IndexedCollection::LocalWithGet)
        },
    )
}

fn unparenthesized(mut expr: Expr) -> Result<Expr, Reason> {
    while let Expr::ParenExpr(paren) = expr {
        expr = paren.expr().ok_or(Reason::NoNode)?;
    }
    Ok(expr)
}

fn bound(sema: &Semantics<'_, RootDatabase>, expr: Expr) -> Result<Constant, Reason> {
    let expr = unparenthesized(expr)?;
    // Inline consts are evaluated even if their body calls a function. Without a
    // numeric value we cannot decide whether a range bound is out of bounds.
    if matches!(&expr, Expr::BlockExpr(block) if block.const_token().is_some()) {
        return Ok(Constant::Unknown);
    }
    // A written cast is outside Clippy's local constant evaluator.
    if matches!(expr, Expr::CastExpr(_)) {
        return Ok(Constant::Runtime);
    }
    let value = crate::constant::direct(sema, &expr)?;
    if value == Constant::Runtime
        && let Expr::PathExpr(path) = expr
        && let Some(path) = path.path()
        && matches!(
            sema.resolve_path(&path),
            Some(PathResolution::Def(ModuleDef::Const(_)))
        )
    {
        return Ok(Constant::Unknown);
    }
    Ok(value)
}

fn argument(sema: &Semantics<'_, RootDatabase>, index: Expr) -> Result<IndexArgument, Reason> {
    let index = unparenthesized(index)?;
    let Expr::RangeExpr(range) = index else {
        return bound(sema, index).map(IndexArgument::Element);
    };
    let start = range.start().map(|start| bound(sema, start)).transpose()?;
    let end = match (range.op_kind(), range.end()) {
        (Some(RangeOp::Exclusive), None) => RangeEnd::Unbounded,
        (Some(RangeOp::Exclusive), Some(end)) => RangeEnd::Exclusive(bound(sema, end)?),
        (Some(RangeOp::Inclusive), Some(end)) => RangeEnd::Inclusive(bound(sema, end)?),
        (None | Some(RangeOp::Inclusive), None) | (None, Some(_)) => return Err(Reason::NoNode),
    };
    Ok(IndexArgument::Range { start, end })
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let index = crate::answer::node::<ast::IndexExpr>(source, span).ok_or(Reason::NoNode)?;
    let base = index.base().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&base)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    if map_string_usize_parameter(sema, &base, &ty) {
        return Ok(Answer::Indexing(Some(Indexing {
            collection: IndexedCollection::HashMapStringUsizeParameter,
            argument: IndexArgument::Element(Constant::Runtime),
        })));
    }
    let Some(collection) = collection(sema.db, &ty).or_else(|| local_with_get(sema, &index, &ty))
    else {
        return Ok(Answer::Indexing(None));
    };
    let result = sema
        .type_of_expr(&index.clone().into())
        .ok_or(Reason::UnknownType)?
        .original;
    if result.is_unknown() {
        return Err(Reason::UnknownType);
    }
    let argument = argument(sema, index.index().ok_or(Reason::NoNode)?)?;
    Ok(Answer::Indexing(Some(Indexing {
        collection,
        argument,
    })))
}

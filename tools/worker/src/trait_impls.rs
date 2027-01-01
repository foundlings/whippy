//! Trait identity, obligations and written derive evidence.
use ra_ap_hir::{
    AssocItem, CallableKind, HasAttrs as _, Impl, LangItem, ModuleDef, PathResolution, Semantics,
    Trait, TraitRef, Type,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, HasArgList, HasAttrs, HasName},
};
use whippy_evidence::{Answer, ImplementationCheck, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    at: Span,
    check: ImplementationCheck,
    exported: &std::cell::RefCell<crate::candidate::Exported>,
) -> Result<Answer, Reason> {
    use ImplementationCheck::{
        CloneOnCopy, CopyIterator, DerivedHash, DerivedOrd, DirectInto, DirectToString,
        InfallibleTryFrom, InherentToString, InherentToStringShadowDisplay, ManualOrd,
        PartialOrdBodyEdit, PartialOrdOnOrd, FormattingTrait,
    };
    let syntax = crate::answer::node::<ast::Impl>(source, at).ok_or(Reason::NoNode)?;
    let imp = sema.to_def(&syntax).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    if matches!(check, InherentToString | InherentToStringShadowDisplay) {
        return inherent_to_string(sema, imp, check).map(Answer::Holds);
    }
    let trait_ref = imp.trait_ref(db).ok_or(Reason::Unresolved)?;
    let expected = match check {
        ImplementationCheck::IntoIterWithoutIter => {
            return crate::into_iter_without_iter::of(sema, source, at, &mut exported.borrow_mut());
        },
        CopyIterator => "iter::traits::iterator::Iterator",
        CloneOnCopy => "clone::Clone",
        PartialOrdOnOrd | PartialOrdBodyEdit | DerivedOrd => "cmp::PartialOrd",
        ManualOrd => "cmp::Ord",
        DerivedHash => "cmp::PartialEq",
        DirectToString => "string::ToString",
        DirectInto => "convert::Into",
        InfallibleTryFrom => "convert::TryFrom",
        FormattingTrait(kind) => match kind {
            whippy_evidence::FormattingTrait::Display => "fmt::Display",
            whippy_evidence::FormattingTrait::Debug => "fmt::Debug",
        },
        InherentToString | InherentToStringShadowDisplay => return Err(Reason::NoNode),
    };
    if imp.is_negative(db) || !standard_trait(db, trait_ref.trait_(), expected) {
        return Ok(Answer::Holds(false));
    }
    let ty = imp.self_ty(db);
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    match check {
        CopyIterator => {
            let Some((adt, arguments)) = ty.as_adt_with_args() else {
                return Ok(Answer::Holds(false));
            };
            if !arguments.is_empty() || adt.module(db).krate(db) != imp.module(db).krate(db) {
                return Ok(Answer::Holds(false));
            }
            Ok(Answer::Holds(ty.is_copy(db)))
        },
        CloneOnCopy => Ok(Answer::Holds(ty.is_copy(db))),
        PartialOrdOnOrd => {
            let applies = same_rhs(&trait_ref)
                && Trait::lang(db, imp.module(db).krate(db), ra_ap_hir::LangItem::Ord)
                    .is_some_and(|ord| ty.impls_trait(db, ord, &[]));
            Ok(Answer::Holds(
                applies && non_canonical_order(sema, &syntax)?,
            ))
        },
        PartialOrdBodyEdit => {
            if !same_rhs(&trait_ref) {
                return Ok(Answer::Holds(false));
            }
            Ok(Answer::Holds(canonical_cmp_is_available(
                sema, &syntax, imp, &ty,
            )?))
        },
        DerivedOrd | DerivedHash if !same_rhs(&trait_ref) => Ok(Answer::Holds(false)),
        DerivedOrd => written_derive(sema, source, &ty, "Ord"),
        ManualOrd => written_derive(sema, source, &ty, "PartialOrd"),
        DerivedHash => written_derive(sema, source, &ty, "Hash"),
        DirectToString | FormattingTrait(_) => Ok(Answer::Holds(true)),
        DirectInto => direct_into(db, &trait_ref, ty),
        InfallibleTryFrom => infallible(db, imp).map(Answer::Holds),
        ImplementationCheck::IntoIterWithoutIter
        | InherentToString
        | InherentToStringShadowDisplay => Err(Reason::NoNode),
    }
}

fn inherent_to_string(
    sema: &Sema<'_>,
    implementation: Impl,
    check: ImplementationCheck,
) -> Result<bool, Reason> {
    let db = sema.db;
    if implementation.trait_ref(db).is_some() {
        return Ok(false);
    }
    let method = implementation
        .items(db)
        .into_iter()
        .find_map(|item| match item {
            AssocItem::Function(function) if function.name(db).as_str() == "to_string" => {
                Some(function)
            },
            AssocItem::Function(_) | AssocItem::Const(_) | AssocItem::TypeAlias(_) => None,
        })
        .ok_or(Reason::NoNode)?;
    if method.self_param(db).is_none() || !method.params_without_self(db).is_empty() {
        return Ok(false);
    }
    let result = method.ret_type(db);
    if result.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if !result.as_adt().is_some_and(|adt| {
        crate::definition::builtin_path(db, ModuleDef::Adt(adt)).as_deref()
            == Some("string::String")
    }) {
        return Ok(false);
    }
    let ty = implementation.self_ty(db);
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let implements_display = Impl::all_for_type(db, ty).into_iter().any(|candidate| {
        candidate
            .trait_ref(db)
            .is_some_and(|from| standard_trait(db, from.trait_(), "fmt::Display"))
    });
    Ok(matches!(
        (check, implements_display),
        (ImplementationCheck::InherentToString, false)
            | (ImplementationCheck::InherentToStringShadowDisplay, true)
    ))
}

fn standard_trait(db: &RootDatabase, trait_: Trait, path: &str) -> bool {
    crate::definition::builtin_path(db, ModuleDef::Trait(trait_)).as_deref() == Some(path)
}

fn same_rhs(trait_ref: &TraitRef<'_>) -> bool {
    trait_ref
        .get_type_argument(0)
        .zip(trait_ref.get_type_argument(1))
        .is_some_and(|(left, right)| left == right)
}

fn direct_into<'db>(
    db: &'db RootDatabase,
    trait_ref: &TraitRef<'db>,
    ty: Type<'db>,
) -> Result<Answer, Reason> {
    let destination = trait_ref.get_type_argument(1).ok_or(Reason::UnknownType)?;
    if destination.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if destination.as_impl_traits(db).is_some() {
        return Ok(Answer::Holds(false));
    }
    let blanket = Impl::all_for_type(db, ty).into_iter().any(|candidate| {
        candidate.trait_ref(db).is_some_and(|from| {
            standard_trait(db, from.trait_(), "convert::From")
                && from
                    .get_type_argument(1)
                    .is_some_and(|input| input.as_type_param(db).is_some())
        })
    });
    Ok(Answer::Holds(!blanket))
}

fn infallible(db: &RootDatabase, imp: Impl) -> Result<bool, Reason> {
    let Some(alias) = imp.items(db).into_iter().find_map(|item| {
        let AssocItem::TypeAlias(alias) = item else {
            return None;
        };
        (alias.name(db).as_str() == "Error").then_some(alias)
    }) else {
        return Ok(false);
    };
    let ty = alias.ty(db);
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(ty.is_never()
        || matches!(ty.as_adt(), Some(ra_ap_hir::Adt::Enum(enumeration))
            if enumeration.variants(db).is_empty()
                && (!enumeration.attrs(db).is_non_exhaustive()
                    || enumeration.module(db).krate(db) == imp.module(db).krate(db))))
}

fn written_derive(
    sema: &Sema<'_>,
    source: &SourceFile,
    ty: &Type<'_>,
    name: &str,
) -> Result<Answer, Reason> {
    let Some((adt, arguments)) = ty.as_adt_with_args() else {
        return Ok(Answer::Spans(Vec::new()));
    };
    // A specialized impl does not match the generic self type of a derive.
    // The public type API does not expose const and lifetime arguments here.
    let db = sema.db;
    let mut parameters = std::collections::HashSet::new();
    if !arguments.iter().all(|arg| {
        arg.as_ref()
            .and_then(|arg| arg.as_type_param(db))
            .is_some_and(|param| parameters.insert(param))
    }) {
        return Ok(Answer::Spans(Vec::new()));
    }
    let Some(adt) = sema.source(adt) else {
        return Ok(Answer::Spans(Vec::new()));
    };
    if adt.file_id != sema.hir_file_for(source.syntax()) {
        return Ok(Answer::Spans(Vec::new()));
    }
    let Some(owner) = ast::AnyHasAttrs::cast(adt.value.syntax().clone()) else {
        return Err(Reason::NoNode);
    };
    let mut spans = Vec::new();
    for attr in owner
        .attrs()
        .filter(|attr| attr.simple_name().as_deref() == Some("derive"))
    {
        for (range, macro_) in crate::derives::written_entries(sema, &attr)? {
            if macro_.is_some_and(|macro_| {
                macro_.module(db).krate(db).is_builtin(db) && macro_.name(db).as_str() == name
            }) {
                spans.push(Span {
                    start: range.start().into(),
                    end: range.end().into(),
                });
            }
        }
    }
    Ok(Answer::Spans(spans))
}

fn canonical_cmp_is_available(
    sema: &Sema<'_>,
    syntax: &ast::Impl,
    implementation: Impl,
    ty: &Type<'_>,
) -> Result<bool, Reason> {
    let db = sema.db;
    let Some(ord) = Trait::lang(db, implementation.module(db).krate(db), LangItem::Ord) else {
        return Err(Reason::Unresolved);
    };
    if !ty.impls_trait(db, ord, &[]) {
        return Ok(false);
    }
    let name = ord
        .items(db)
        .into_iter()
        .find_map(|item| match item {
            AssocItem::Function(method) if method.name(db).as_str() == "cmp" => {
                Some(method.name(db))
            },
            AssocItem::Function(_) | AssocItem::Const(_) | AssocItem::TypeAlias(_) => None,
        })
        .ok_or(Reason::Unresolved)?;
    let method = partial_cmp_method(sema, syntax).ok_or(Reason::NoNode)?;
    let body = method.body().ok_or(Reason::NoNode)?;
    let scope = sema.scope(body.syntax()).ok_or(Reason::Unresolved)?;
    let receiver = ty.add_reference(db, ra_ap_hir::Mutability::Shared);
    let mut found_ord = false;
    let competing = receiver.iterate_method_candidates(db, &scope, Some(&name), |method| {
        if crate::definition::builtin_trait_method(db, method, "cmp::Ord") {
            found_ord = true;
            None
        } else {
            Some(())
        }
    });
    Ok(found_ord && competing.is_none())
}

fn partial_cmp_method(sema: &Sema<'_>, syntax: &ast::Impl) -> Option<ast::Fn> {
    syntax
        .assoc_item_list()
        .into_iter()
        .flat_map(|list| list.assoc_items())
        .find_map(|item| {
            let ast::AssocItem::Fn(method) = item else {
                return None;
            };
            (method.name()?.text() == "partial_cmp" && sema.to_def(&method).is_some())
                .then_some(method)
        })
}

fn non_canonical_order(sema: &Sema<'_>, syntax: &ast::Impl) -> Result<bool, Reason> {
    let Some(method) = partial_cmp_method(sema, syntax) else {
        return Ok(false);
    };
    let block = method
        .body()
        .and_then(|body| body.stmt_list())
        .ok_or(Reason::NoNode)?;
    let expression = if let Some(tail) = block.tail_expr() {
        if block.statements().next().is_some() {
            return Ok(true);
        }
        tail
    } else if let Some(ast::Stmt::ExprStmt(first)) = block.statements().next() {
        let Some(ast::Expr::ReturnExpr(ret)) = first.expr().and_then(ungroup) else {
            return Ok(true);
        };
        ret.expr().ok_or(Reason::NoNode)?
    } else {
        return Ok(true);
    };
    let expression = ungroup(expression).ok_or(Reason::NoNode)?;
    let comparison = if let ast::Expr::CallExpr(call) = &expression
        && let Some(args) = call.arg_list()
        && args.args().count() == 1
    {
        let Some(ast::Expr::PathExpr(callee)) = call.expr().and_then(ungroup) else {
            return Ok(true);
        };
        let path = callee.path().ok_or(Reason::NoNode)?;
        let definition = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
        if !matches!(definition, PathResolution::Def(ModuleDef::EnumVariant(variant))
            if variant.name(sema.db).as_str() == "Some"
                && crate::definition::builtin_path(sema.db, ModuleDef::Adt(variant.parent_enum(sema.db).into())).as_deref() == Some("option::Option"))
        {
            return Ok(true);
        }
        args.args().next()
    } else if let ast::Expr::MethodCallExpr(call) = &expression
        && call.name_ref().is_some_and(|name| name.text() == "into")
    {
        let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
        if !crate::definition::builtin_trait_method(sema.db, function, "convert::Into") {
            return Ok(true);
        }
        call.receiver()
    } else {
        return Ok(true);
    };
    let comparison = comparison.and_then(ungroup).ok_or(Reason::NoNode)?;
    let function = if let ast::Expr::MethodCallExpr(call) = &comparison
        && call.name_ref().is_some_and(|name| name.text() == "cmp")
        && call.receiver().and_then(ungroup).is_some_and(|receiver| {
            matches!(receiver, ast::Expr::PathExpr(path)
                if path.path().and_then(|path| path.as_single_name_ref())
                    .is_some_and(|name| name.text() == "self"))
        }) {
        sema.resolve_method_call(call).ok_or(Reason::Unresolved)?
    } else if let ast::Expr::CallExpr(call) = &comparison
        && call.arg_list().is_some_and(|args| args.args().count() == 2)
    {
        let callee = call.expr().ok_or(Reason::NoNode)?;
        let callable = sema
            .resolve_expr_as_callable(&callee)
            .ok_or(Reason::Unresolved)?;
        let CallableKind::Function(function) = callable.kind() else {
            return Ok(true);
        };
        function
    } else {
        return Ok(true);
    };
    Ok(!crate::definition::builtin_trait_method(
        sema.db, function, "cmp::Ord",
    ))
}

fn ungroup(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expression {
        expression = paren.expr()?;
    }
    Some(expression)
}

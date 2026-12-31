//! What calls and imports resolve to.
use ra_ap_hir::{Semantics, AsAssocItem, AssocItemContainer, LangItem, ModuleDef, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::ast;
use whippy_evidence::{Definition, Item, Origin, Owner};

pub fn origin(db: &RootDatabase, krate: ra_ap_hir::Crate) -> Origin {
    if krate.is_builtin(db) {
        Origin::Builtin
    } else if krate.origin(db).is_local() {
        Origin::Local
    } else {
        Origin::Dependency
    }
}

/// Canonical path of a definition in the sysroot.
pub fn builtin_path(db: &RootDatabase, definition: ModuleDef) -> Option<String> {
    let krate = definition.module(db)?.krate(db);
    krate
        .is_builtin(db)
        .then(|| definition.canonical_path(db, krate.edition(db)))
        .flatten()
}

pub fn method(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::MethodCallExpr,
) -> Option<Definition> {
    sema.resolve_method_call(call)
        .map(|function| function_definition(sema.db, function))
}

pub fn call(sema: &Semantics<'_, RootDatabase>, call: &ast::CallExpr) -> Option<Definition> {
    let ast::Expr::PathExpr(callee) = call.expr()? else {
        return None;
    };
    match sema.resolve_path(&callee.path()?)? {
        ra_ap_hir::PathResolution::Def(ModuleDef::Function(function)) => {
            Some(function_definition(sema.db, function))
        },
        ra_ap_hir::PathResolution::Def(_)
        | ra_ap_hir::PathResolution::Local(_)
        | ra_ap_hir::PathResolution::TypeParam(_)
        | ra_ap_hir::PathResolution::ConstParam(_)
        | ra_ap_hir::PathResolution::SelfType(_)
        | ra_ap_hir::PathResolution::BuiltinAttr(_)
        | ra_ap_hir::PathResolution::ToolModule(_)
        | ra_ap_hir::PathResolution::DeriveHelper(_) => None,
    }
}

pub(crate) fn function_definition(db: &RootDatabase, function: ra_ap_hir::Function) -> Definition {
    let name = function.name(db).as_str().to_owned();
    let owner = owner(db, function);
    Definition::Method { owner, name }
}

fn owner(db: &RootDatabase, function: ra_ap_hir::Function) -> Owner {
    let Some(item) = function.as_assoc_item(db) else {
        return Owner::Free;
    };
    let AssocItemContainer::Impl(implementation) = item.container(db) else {
        return Owner::Trait;
    };
    if let Some(trait_) = implementation.trait_(db) {
        let lang_item = match function.name(db).as_str() {
            "add" => LangItem::Add,
            "add_assign" => LangItem::AddAssign,
            "sub_assign" => LangItem::SubAssign,
            _ => return Owner::Trait,
        };
        let krate = function.module(db).krate(db);
        if krate.is_builtin(db)
            && Trait::lang(db, krate, lang_item) == Some(trait_)
            && implementation
                .self_ty(db)
                .strip_references()
                .is_int_or_uint()
        {
            return Owner::CoreIntegerOperator;
        }
        return Owner::Trait;
    }
    let Some(adt) = implementation.self_ty(db).as_adt() else {
        return Owner::NonAdt;
    };
    let krate = adt.module(db).krate(db);
    let Some(path) = ModuleDef::Adt(adt).canonical_path(db, krate.edition(db)) else {
        return Owner::Unnamed;
    };
    Owner::Inherent {
        origin: origin(db, krate),
        path,
    }
}

/// Whether an associated function is declared by the named sysroot trait.
pub fn builtin_trait_method(db: &RootDatabase, function: ra_ap_hir::Function, path: &str) -> bool {
    let Some(item) = function.as_assoc_item(db) else {
        return false;
    };
    let owner = match item.container(db) {
        AssocItemContainer::Trait(owner) => Some(owner),
        AssocItemContainer::Impl(implementation) => implementation.trait_(db),
    };
    owner.is_some_and(|owner| {
        let krate = owner.module(db).krate(db);
        krate.is_builtin(db)
            && ModuleDef::Trait(owner)
                .canonical_path(db, krate.edition(db))
                .as_deref()
                == Some(path)
    })
}

pub fn glob_member(
    sema: &Semantics<'_, RootDatabase>,
    source: &ra_ap_syntax::SourceFile,
    usage: whippy_evidence::Span,
    import: whippy_evidence::Span,
) -> Result<whippy_evidence::Answer, whippy_evidence::Reason> {
    use crate::answer::node;
    use ra_ap_hir::PathResolution;
    use whippy_evidence::{Answer, Reason};
    let tree = node::<ast::UseTree>(source, import).ok_or(Reason::NoNode)?;
    let path = tree.path().ok_or(Reason::NoNode)?;
    let PathResolution::Def(ModuleDef::Module(module)) =
        sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::Holds(false));
    };
    let reference = node::<ast::Path>(source, usage).ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&reference).ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(matches!(resolution, PathResolution::Def(def)
        if def.module(sema.db) == Some(module))))
}

pub fn import(sema: &Semantics<'_, RootDatabase>, tree: &ast::UseTree) -> Option<Definition> {
    if tree.star_token().is_some() || tree.use_tree_list().is_some() || tree.rename().is_some() {
        return None;
    }
    let item = match sema.resolve_path(&tree.path()?)? {
        ra_ap_hir::PathResolution::Def(
            ModuleDef::Adt(_)
            | ModuleDef::Const(_)
            | ModuleDef::Static(_)
            | ModuleDef::EnumVariant(_)
            | ModuleDef::Function(_),
        ) => Item::Value,
        ra_ap_hir::PathResolution::Def(_)
        | ra_ap_hir::PathResolution::Local(_)
        | ra_ap_hir::PathResolution::TypeParam(_)
        | ra_ap_hir::PathResolution::ConstParam(_)
        | ra_ap_hir::PathResolution::SelfType(_)
        | ra_ap_hir::PathResolution::BuiltinAttr(_)
        | ra_ap_hir::PathResolution::ToolModule(_)
        | ra_ap_hir::PathResolution::DeriveHelper(_) => Item::Other,
    };
    Some(Definition::Item(item))
}

//! Whether an exported function only computes, so that dropping its result is
//! a mistake. Anything that could change something outside counts as doing so.
use std::collections::HashSet;
use ra_ap_hir::{
    Adt, AsAssocItem, AssocItemContainer, Function, HasVisibility, Module, ModuleDef,
    PathResolution, ScopeDef, Semantics, Type, Visibility,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, ast, ast::BinaryOp};
use whippy_evidence::{Answer, Reason, Span};
use crate::answer::node;

type Sema<'db> = Semantics<'db, RootDatabase>;

/// Items reachable from outside the crate, through public modules and re-exports.
#[derive(Default)]
pub struct Exported {
    crates: std::collections::HashMap<ra_ap_hir::Crate, HashSet<ModuleDef>>,
}

impl Exported {
    /// Return no answer when this compilation has no dependency to represent an external crate.
    pub(crate) fn externally_contains(
        &mut self,
        sema: &Sema<'_>,
        krate: ra_ap_hir::Crate,
        item: ModuleDef,
    ) -> Option<bool> {
        krate.dependencies(sema.db).first()?;
        Some(self.contains(sema, krate, item))
    }

    pub(crate) fn contains(
        &mut self,
        sema: &Sema<'_>,
        krate: ra_ap_hir::Crate,
        item: ModuleDef,
    ) -> bool {
        let db = sema.db;
        self.crates
            .entry(krate)
            .or_insert_with(|| {
                // Seen from another crate, only public entries remain.
                let outside = krate
                    .dependencies(db)
                    .first()
                    .map(|dependency| dependency.krate.root_module(db));
                let mut found = HashSet::new();
                let mut modules: Vec<Module> = vec![krate.root_module(db)];
                while let Some(module) = modules.pop() {
                    for (_, entry) in module.scope(db, outside) {
                        let ScopeDef::ModuleDef(definition) = entry else {
                            continue;
                        };
                        if found.insert(definition)
                            && let ModuleDef::Module(inner) = definition
                            && inner.krate(db) == krate
                        {
                            modules.push(inner);
                        }
                    }
                }
                found
            })
            .contains(&item)
    }
}

/// An enum without variants or the never type: a value that cannot exist.
fn uninhabited(db: &RootDatabase, ty: &Type<'_>) -> bool {
    ty.is_never() || matches!(ty.as_adt(), Some(Adt::Enum(item)) if item.variants(db).is_empty())
}

/// Whether the compiler already complains when a value of this type is dropped.
fn must_use(sema: &Sema<'_>, ty: &Type<'_>, depth: u8) -> bool {
    let db = sema.db;
    let Some(next) = depth.checked_sub(1) else {
        return true;
    };
    if let Some((inner, _)) = ty.as_reference() {
        return must_use(sema, &inner, next);
    }
    if ty.is_tuple() {
        return ty
            .tuple_fields(db)
            .iter()
            .any(|field| must_use(sema, field, next));
    }
    let Some(adt) = ty.as_adt() else {
        return false;
    };
    let name = adt.name(db);
    let mut arguments = ty.type_arguments();
    if name.as_str() == "Result" {
        return match (arguments.next(), arguments.next()) {
            (Some(value), Some(error)) if uninhabited(db, &error) => must_use(sema, &value, next),
            _ => true,
        };
    }
    if name.as_str() == "Box" {
        return arguments
            .next()
            .is_some_and(|value| must_use(sema, &value, next));
    }
    sema.source(adt)
        .is_some_and(|found| crate::resolved::marked(&found.value))
}

/// Whether the value itself holds interior mutability; pointers end the search.
fn unfrozen<'db>(
    db: &'db RootDatabase,
    ty: &Type<'db>,
    depth: u8,
    seen: &mut HashSet<Adt>,
) -> bool {
    let Some(next) = depth.checked_sub(1) else {
        return false;
    };
    if ty.is_tuple() {
        return ty
            .tuple_fields(db)
            .iter()
            .any(|field| unfrozen(db, field, next, seen));
    }
    let Some(adt) = ty.as_adt() else {
        return false;
    };
    let name = adt.name(db);
    if name.as_str() == "UnsafeCell" {
        return true;
    }
    if name.as_str() == "PhantomData" || !seen.insert(adt) {
        return false;
    }
    let fields = match adt {
        Adt::Struct(item) => item.fields(db),
        Adt::Union(item) => item.fields(db),
        Adt::Enum(item) => item
            .variants(db)
            .into_iter()
            .flat_map(|variant| variant.fields(db))
            .collect(),
    };
    fields
        .into_iter()
        .any(|field| unfrozen(db, &field.ty(db), next, seen))
}

/// Clippy's notion of a parameter the caller can observe changes through.
/// Anything it cannot see into, such as a trait object, a function pointer or a
/// type parameter, counts.
fn mutable<'db>(db: &'db RootDatabase, ty: &Type<'db>, depth: u8) -> bool {
    let Some(next) = depth.checked_sub(1) else {
        return false;
    };
    if ty.is_mutable_reference() {
        return true;
    }
    if let Some((inner, _)) = ty.as_reference() {
        return mutable(db, &inner, next);
    }
    if ty.is_raw_ptr() {
        return ty
            .remove_raw_ptr()
            .is_some_and(|inner| mutable(db, &inner, next));
    }
    if ty.is_tuple() {
        return ty
            .tuple_fields(db)
            .iter()
            .any(|field| mutable(db, field, next));
    }
    if let Some((element, _)) = ty.as_array(db) {
        return mutable(db, &element, next);
    }
    if let Some(element) = ty.as_slice() {
        return mutable(db, &element, next);
    }
    if ty.is_bool() || ty.is_char() || ty.is_int_or_uint() || ty.is_float() || ty.is_str() {
        return false;
    }
    let Some(adt) = ty.as_adt() else {
        return true;
    };
    let shared = matches!(adt.name(db).as_str(), "Rc" | "Arc");
    unfrozen(db, ty, 6, &mut HashSet::new())
        || shared
            && ty
                .type_arguments()
                .any(|argument| mutable(db, &argument, next))
}

pub(crate) fn exported(sema: &Sema<'_>, function: Function, known: &mut Exported) -> bool {
    let db = sema.db;
    if function.visibility(db) != Visibility::Public {
        return false;
    }
    let krate = function.module(db).krate(db);
    match function.as_assoc_item(db).map(|item| item.container(db)) {
        None => known.contains(sema, krate, ModuleDef::Function(function)),
        Some(AssocItemContainer::Impl(owner)) => owner
            .self_ty(db)
            .as_adt()
            .is_some_and(|adt| known.contains(sema, krate, ModuleDef::Adt(adt))),
        Some(AssocItemContainer::Trait(_)) => false,
    }
}

/// Whether a path names a function item, which Clippy treats as mutable, or a
/// mutable static.
fn effectful(sema: &Sema<'_>, expr: &ast::Expr) -> bool {
    let ast::Expr::PathExpr(written) = expr else {
        return false;
    };
    match written.path().and_then(|path| sema.resolve_path(&path)) {
        Some(PathResolution::Def(
            ModuleDef::Function(_) | ModuleDef::EnumVariant(_) | ModuleDef::Adt(_),
        )) => true,
        Some(PathResolution::Def(ModuleDef::Static(item))) => item.is_mut(sema.db),
        _ => false,
    }
}

fn writes_static(sema: &Sema<'_>, expr: &ast::Expr) -> bool {
    let ast::Expr::PathExpr(written) = expr else {
        return false;
    };
    matches!(
        written.path().and_then(|path| sema.resolve_path(&path)),
        Some(PathResolution::Def(ModuleDef::Static(item))) if item.is_mut(sema.db)
    )
}

/// Clippy's test for a body with effects: it passes a function item on, or
/// writes or borrows a mutable static.
fn affects_outside(sema: &Sema<'_>, body: &ast::BlockExpr) -> bool {
    body.syntax().descendants().any(|node| {
        if let Some(arguments) = ast::ArgList::cast(node.clone()) {
            return arguments.args().any(|argument| effectful(sema, &argument));
        }
        if let Some(borrow) = ast::RefExpr::cast(node.clone()) {
            return borrow.mut_token().is_some()
                && borrow
                    .expr()
                    .is_some_and(|inner| writes_static(sema, &inner));
        }
        ast::BinExpr::cast(node).is_some_and(|assignment| {
            matches!(assignment.op_kind(), Some(BinaryOp::Assignment { .. }))
                && assignment
                    .lhs()
                    .is_some_and(|target| writes_static(sema, &target))
        })
    })
}

pub fn must_use_candidate(
    sema: &Sema<'_>,
    source: &ast::SourceFile,
    span: Span,
    known: &mut Exported,
) -> Result<Answer, Reason> {
    let name = node::<ast::Name>(source, span).ok_or(Reason::NoNode)?;
    let written = name
        .syntax()
        .parent()
        .and_then(ast::Fn::cast)
        .ok_or(Reason::NoNode)?;
    let function = sema.to_def(&written).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    if !exported(sema, function, known) {
        return Ok(Answer::Holds(false));
    }
    let result = function.ret_type(db);
    if result.is_unknown() {
        return Err(Reason::UnknownType);
    }
    let silent = result.is_unit()
        || uninhabited(db, &result)
        || result.as_impl_traits(db).is_some()
        || result.as_dyn_trait().is_some()
        || must_use(sema, &result, 4)
        || function
            .assoc_fn_params(db)
            .iter()
            .any(|parameter| mutable(db, parameter.ty(), 6))
        || written
            .body()
            .is_some_and(|body| affects_outside(sema, &body));
    Ok(Answer::Holds(!silent))
}

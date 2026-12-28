use ra_ap_hir::{
    AsAssocItem, AssocItemContainer, BuiltinType, Const, ModuleDef, PathResolution, Semantics,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::ast;
use whippy_evidence::{Definition, Item};

pub fn definition(
    sema: &Semantics<'_, RootDatabase>,
    expression: &ast::PathExpr,
) -> Option<Definition> {
    let PathResolution::Def(ModuleDef::Const(constant)) = sema.resolve_path(&expression.path()?)?
    else {
        return None;
    };
    let builtin_epsilon = float_owner(sema, constant).is_some()
        && constant
            .name(sema.db)
            .is_some_and(|name| name.as_str() == "EPSILON");
    Some(Definition::Item(if builtin_epsilon {
        Item::PrimitiveFloatEpsilon
    } else {
        Item::Value
    }))
}

pub(crate) fn float_owner(
    sema: &Semantics<'_, RootDatabase>,
    constant: Const,
) -> Option<BuiltinType> {
    let item = constant.as_assoc_item(sema.db)?;
    let AssocItemContainer::Impl(owner) = item.container(sema.db) else {
        return None;
    };
    if !owner.module(sema.db).krate(sema.db).is_builtin(sema.db) || owner.trait_(sema.db).is_some()
    {
        return None;
    }
    owner
        .self_ty(sema.db)
        .as_builtin()
        .filter(|ty| matches!(ty.name().as_str(), "f16" | "f32" | "f64" | "f128"))
}

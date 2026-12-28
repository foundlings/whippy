use ra_ap_hir::{AsAssocItem, AssocItemContainer, ModuleDef, PathResolution, Semantics};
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
    let builtin_epsilon = constant.as_assoc_item(sema.db).is_some_and(|associated| {
        let AssocItemContainer::Impl(owner) = associated.container(sema.db) else {
            return false;
        };
        owner.module(sema.db).krate(sema.db).is_builtin(sema.db)
            && owner.trait_(sema.db).is_none()
            && owner
                .self_ty(sema.db)
                .as_builtin()
                .is_some_and(|ty| matches!(ty.name().as_str(), "f16" | "f32" | "f64" | "f128"))
            && constant
                .name(sema.db)
                .is_some_and(|name| name.as_str() == "EPSILON")
    });
    Some(Definition::Item(if builtin_epsilon {
        Item::PrimitiveFloatEpsilon
    } else {
        Item::Value
    }))
}

use ra_ap_hir::{AsAssocItem, AssocItemContainer, Function, LangItem, ModuleDef, Trait, Type};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, CloneEffect, Definition, Origin, Owner, Reason, Span};

use crate::{
    definition,
    extraction::{self, Sema},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Conversion {
    Owned,
    String,
    Vector,
    Path,
    OsString,
    Cow,
}

pub(crate) fn conversion(sema: &Sema<'_>, function: Function) -> Option<Conversion> {
    let db = sema.db;
    let name = function.name(db);
    let trait_method = |path| definition::builtin_trait_method(db, function, path);
    match name.as_str() {
        "to_owned" if trait_method("borrow::ToOwned") => return Some(Conversion::Owned),
        "to_string" if trait_method("string::ToString") => return Some(Conversion::String),
        _ => {},
    }
    if !function.module(db).krate(db).is_builtin(db) {
        return None;
    }
    let AssocItemContainer::Impl(owner) = function.as_assoc_item(db)?.container(db) else {
        return None;
    };
    if owner.trait_(db).is_some() {
        return None;
    }
    let ty = owner.self_ty(db);
    match (name.as_str(), builtin_type(sema, &ty).as_deref()) {
        ("to_vec", _) if ty.is_slice() => Some(Conversion::Vector),
        ("to_path_buf", Some("path::Path")) => Some(Conversion::Path),
        ("to_os_string", Some("ffi::os_str::OsStr")) => Some(Conversion::OsString),
        ("into_owned", Some("borrow::Cow")) => Some(Conversion::Cow),
        _ => None,
    }
}

pub(crate) fn builtin_type(sema: &Sema<'_>, ty: &Type<'_>) -> Option<String> {
    definition::builtin_path(sema.db, ModuleDef::Adt(ty.as_adt()?))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = extraction::call(source, span)?;
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let Some(conversion) = conversion(sema, function) else {
        return Ok(Answer::CloneEffect(CloneEffect::Neither));
    };
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let input = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    let output = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(call))
        .ok_or(Reason::UnknownType)?
        .original;
    // The specific diagnostic takes precedence even when its level is allow.
    if conversion == Conversion::Owned
        && builtin_type(sema, &output).as_deref() == Some("borrow::Cow")
    {
        return Ok(Answer::CloneEffect(CloneEffect::ClonesCow));
    }
    let implementation = input.strip_references();
    let clone_trait = Trait::lang(
        sema.db,
        function.module(sema.db).krate(sema.db),
        LangItem::Clone,
    );
    let holds = conversion != Conversion::Cow
        && !(input.is_reference() && conversion == Conversion::Owned)
        && implementation.as_adt().is_some()
        && output == implementation
        && clone_trait.is_some_and(|clone_trait| output.impls_trait(sema.db, clone_trait, &[]));
    Ok(Answer::CloneEffect(if holds {
        CloneEffect::ImplicitClone
    } else {
        CloneEffect::Neither
    }))
}

pub fn redundant_owned(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = extraction::call(source, span)?;
    if let Some(is_standard_path_join) = path_join_receiver(sema, &call)
        && !is_standard_path_join
    {
        return Ok(Answer::Holds(false));
    }
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let input = sema
        .type_of_expr(&call.receiver().ok_or(Reason::NoNode)?)
        .ok_or(Reason::UnknownType)?
        .original;
    let output = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(call))
        .ok_or(Reason::UnknownType)?
        .original;
    let owned = matches!(
        builtin_type(sema, &input).as_deref(),
        Some("string::String" | "path::PathBuf" | "ffi::os_str::OsString")
    );
    Ok(Answer::Holds(
        owned
            && input == output
            && (definition::builtin_trait_method(sema.db, function, "clone::Clone")
                || matches!(
                    conversion(sema, function),
                    Some(
                        Conversion::Owned
                            | Conversion::String
                            | Conversion::Path
                            | Conversion::OsString
                    )
                )),
    ))
}

fn path_join_receiver(sema: &Sema<'_>, clone: &ast::MethodCallExpr) -> Option<bool> {
    let join = ast::MethodCallExpr::cast(clone.syntax().parent()?)?;
    if join.name_ref()?.text() != "join" || join.receiver()?.syntax() != clone.syntax() {
        return None;
    }
    Some(matches!(
        definition::method(sema, &join),
        Some(Definition::Method {
            owner: Owner::Inherent {
                origin: Origin::Builtin,
                path,
            },
            name,
        }) if path == "path::Path" && name == "join"
    ))
}

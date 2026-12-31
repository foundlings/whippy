//! Inspect value layout only after resolving the map to a standard collection.
use ra_ap_hir::{ModuleDef, PathResolution, Type};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasGenericArgs};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, extraction::Sema, implicit_clone::builtin_type};

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let map = if let Some(path) = node::<ast::PathType>(source, span) {
        written_type(sema, &path).ok_or(Reason::UnknownType)?
    } else {
        let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
        let Some(whippy_evidence::Definition::Method {
            owner:
                whippy_evidence::Owner::Inherent {
                    origin: whippy_evidence::Origin::Builtin,
                    path,
                },
            ..
        }) = crate::definition::call(sema, &call)
        else {
            return Ok(Answer::Holds(false));
        };
        if !standard_map(&path) {
            return Ok(Answer::Holds(false));
        }
        sema.type_of_expr(&ast::Expr::CallExpr(call))
            .ok_or(Reason::UnknownType)?
            .original
    };
    if !builtin_type(sema, &map).is_some_and(|path| standard_map(&path)) {
        return Ok(Answer::Holds(false));
    }
    let value = map.type_arguments().nth(1).ok_or(Reason::UnknownType)?;
    if value.contains_unknown() || !value.generic_params(sema.db).is_empty() {
        return Err(Reason::UnknownType);
    }
    let layout = value
        .layout(sema.db)
        .map_err(|_error| Reason::UnknownLayout)?;
    Ok(Answer::Holds(layout.size() == 0))
}

fn standard_map(path: &str) -> bool {
    matches!(
        path,
        "collections::hash::map::HashMap" | "collections::btree::map::BTreeMap"
    )
}

fn written_type<'db>(sema: &Sema<'db>, path: &ast::PathType) -> Option<Type<'db>> {
    if let Some(ty) = static_type(sema, path) {
        return Some(ty);
    }
    let exact = sema.resolve_type(&ast::Type::PathType(path.clone()))?;
    if !exact.contains_unknown()
        || !builtin_type(sema, &exact).is_some_and(|path| standard_map(&path))
    {
        return Some(exact);
    }
    let declaration = path.syntax().parent().and_then(ast::LetStmt::cast)?;
    let inferred = sema.type_of_pat(&declaration.pat()?)?.original;
    (inferred.as_adt() == exact.as_adt()).then_some(inferred)
}

fn static_type<'db>(sema: &Sema<'db>, written: &ast::PathType) -> Option<Type<'db>> {
    let item = written.syntax().ancestors().find_map(ast::Static::cast)?;
    let declaration = item.ty()?;
    let ty = sema.to_def(&item)?.ty(sema.db);
    if declaration.syntax() == written.syntax() {
        return Some(ty);
    }

    // Resolve the enclosing ADT before mapping its written argument position
    // to the instantiated type. An alias may rearrange or replace parameters.
    let ast::Type::PathType(wrapper) = declaration else {
        return None;
    };
    let path = wrapper.path()?;
    let PathResolution::Def(ModuleDef::Adt(outer)) = sema.resolve_path(&path)? else {
        return None;
    };
    if ty.as_adt() != Some(outer) {
        return None;
    }
    let args = path.segment()?.generic_arg_list()?;
    let index = args
        .generic_args()
        .filter_map(|argument| match argument {
            ast::GenericArg::TypeArg(arg) => arg.ty(),
            ast::GenericArg::AssocTypeArg(_)
            | ast::GenericArg::ConstArg(_)
            | ast::GenericArg::LifetimeArg(_) => None,
        })
        .position(|arg| arg.syntax() == written.syntax())?;
    ty.type_arguments().nth(index)
}

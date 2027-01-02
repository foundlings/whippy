use ra_ap_hir::{AssocItem, CallableKind, Function, Impl, Local, ModuleDef, PathResolution};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    answer::node,
    extraction::{self, Sema},
};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let assignment = node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let lhs = extraction::ungroup(assignment.lhs().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let rhs = extraction::ungroup(assignment.rhs().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let Some((function, source_value)) = clone_call(sema, &rhs)? else {
        return Ok(Answer::Holds(false));
    };
    if function.name(sema.db).as_str() != "clone"
        || !crate::definition::builtin_trait_method(sema.db, function, "clone::Clone")
    {
        return Ok(Answer::Holds(false));
    }
    let destination = target_local(sema, &lhs).ok_or(Reason::Unresolved)?;
    let source_local = source_parameter(sema, &source_value).ok_or(Reason::Unresolved)?;
    if destination == source_local {
        return Err(Reason::Unresolved);
    }
    if !assignable(sema, &lhs, destination)
        || !destination_initialized(sema, destination, assignment.syntax())?
    {
        return Ok(Answer::Holds(false));
    }
    let cloned_type = sema.type_of_expr(&rhs).ok_or(Reason::UnknownType)?.original;
    if cloned_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if destination.ty(sema.db).strip_references() != cloned_type {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(has_explicit_clone_from(sema, cloned_type)))
}

fn clone_call(
    sema: &Sema<'_>,
    expression: &ast::Expr,
) -> Result<Option<(Function, ast::Expr)>, Reason> {
    match expression {
        ast::Expr::MethodCallExpr(call) => {
            if !call
                .name_ref()
                .is_some_and(|name| matches!(&*name.text(), "clone" | "to_owned"))
                || call
                    .arg_list()
                    .is_none_or(|args| args.args().next().is_some())
            {
                return Ok(None);
            }
            let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
            let receiver = call.receiver().ok_or(Reason::NoNode)?;
            Ok(Some((function, receiver)))
        },
        ast::Expr::CallExpr(call) => {
            let Some(arguments) = call.arg_list() else {
                return Ok(None);
            };
            let mut arguments = arguments.args();
            let Some(argument) = arguments.next() else {
                return Ok(None);
            };
            if arguments.next().is_some() {
                return Ok(None);
            }
            let callee = call.expr().ok_or(Reason::NoNode)?;
            let Some(callable) = sema.resolve_expr_as_callable(&callee) else {
                return Err(Reason::Unresolved);
            };
            let CallableKind::Function(function) = callable.kind() else {
                return Ok(None);
            };
            Ok(Some((function, argument)))
        },
        _ => Ok(None),
    }
}

fn path_local<'db>(sema: &Sema<'db>, expression: &ast::Expr) -> Option<Local<'db>> {
    let ast::Expr::PathExpr(path) = extraction::ungroup(expression.clone())? else {
        return None;
    };
    match sema.resolve_path(&path.path()?)? {
        PathResolution::Local(local) => Some(local),
        PathResolution::Def(_)
        | PathResolution::TypeParam(_)
        | PathResolution::ConstParam(_)
        | PathResolution::SelfType(_)
        | PathResolution::BuiltinAttr(_)
        | PathResolution::ToolModule(_)
        | PathResolution::DeriveHelper(_) => None,
    }
}

fn target_local<'db>(sema: &Sema<'db>, lhs: &ast::Expr) -> Option<Local<'db>> {
    match lhs {
        ast::Expr::PathExpr(_) => path_local(sema, lhs),
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
            path_local(sema, &prefix.expr()?)
        },
        _ => None,
    }
}

fn source_parameter<'db>(sema: &Sema<'db>, source: &ast::Expr) -> Option<Local<'db>> {
    let local = path_local(sema, source)?;
    local.is_param(sema.db).then_some(local)
}

fn assignable<'db>(sema: &Sema<'db>, lhs: &ast::Expr, local: Local<'db>) -> bool {
    match lhs {
        ast::Expr::PathExpr(_) => local.is_mut(sema.db),
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
            local.ty(sema.db).is_mutable_reference()
        },
        _ => false,
    }
}

fn destination_initialized<'db>(
    sema: &Sema<'db>,
    destination: Local<'db>,
    assignment: &ra_ap_syntax::SyntaxNode,
) -> Result<bool, Reason> {
    if destination.is_param(sema.db) {
        return Ok(true);
    }
    let mut sources = destination.sources(sema.db).into_iter();
    let binding = sources
        .next()
        .and_then(|source| source.into_ident_pat())
        .ok_or(Reason::Unresolved)?;
    if sources.next().is_some() {
        return Err(Reason::Unresolved);
    }
    let statement = binding
        .syntax()
        .ancestors()
        .find_map(ast::LetStmt::cast)
        .ok_or(Reason::Unresolved)?;
    let initializer = statement.initializer().ok_or(Reason::Unresolved)?;
    if !constructor_path(sema, &initializer) {
        return Err(Reason::Unresolved);
    }
    let Some(function) = assignment.ancestors().find_map(ast::Fn::cast) else {
        return Err(Reason::Unresolved);
    };
    let boundary = assignment.text_range().start();
    for node in function.syntax().descendants() {
        let Some(path) = ast::PathExpr::cast(node) else {
            continue;
        };
        if path.syntax().text_range().start() >= boundary {
            continue;
        }
        if path_local(sema, &ast::Expr::PathExpr(path)) == Some(destination) {
            return Err(Reason::Unresolved);
        }
    }
    Ok(true)
}

fn constructor_path(sema: &Sema<'_>, expression: &ast::Expr) -> bool {
    let Some(ast::Expr::PathExpr(path)) = extraction::ungroup(expression.clone()) else {
        return false;
    };
    matches!(
        path.path().and_then(|path| sema.resolve_path(&path)),
        Some(PathResolution::Def(ModuleDef::Adt(_)))
    )
}

fn has_explicit_clone_from<'db>(sema: &Sema<'db>, ty: ra_ap_hir::Type<'db>) -> bool {
    let Some(adt) = ty.as_adt() else {
        return false;
    };
    Impl::all_for_type(sema.db, ty)
        .into_iter()
        .any(|implementation| {
            implementation.trait_ref(sema.db).is_some_and(|trait_ref| {
                crate::definition::builtin_path(sema.db, ModuleDef::Trait(trait_ref.trait_()))
                    .as_deref()
                    == Some("clone::Clone")
                    && implementation.self_ty(sema.db).as_adt() == Some(adt)
                    && implementation.items(sema.db).into_iter().any(|item| {
                        matches!(item, AssocItem::Function(function)
                        if function.name(sema.db).as_str() == "clone_from")
                    })
            })
        })
}

/// Checks owned dereference assignments whose payload has an explicit `Clone::clone_from`.
pub fn boxed(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let assignment = node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let lhs = extraction::ungroup(assignment.lhs().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let ast::Expr::PrefixExpr(dereference) = &lhs else {
        return Ok(Answer::Holds(false));
    };
    if dereference.op_kind() != Some(ast::UnaryOp::Deref) {
        return Ok(Answer::Holds(false));
    }
    let destination_expr =
        extraction::ungroup(dereference.expr().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let destination = path_local(sema, &destination_expr).ok_or(Reason::Unresolved)?;
    if !destination.is_param(sema.db) || !destination.is_mut(sema.db) {
        return Ok(Answer::Holds(false));
    }
    let wrapper = destination.ty(sema.db);
    let Some(adt) = wrapper.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    let payload = if crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
        == Some("boxed::Box")
    {
        wrapper.type_arguments().next().ok_or(Reason::UnknownType)?
    } else {
        // The target can differ from every generic argument. Resolve the place
        // itself and verify that the concrete wrapper permits mutation through it.
        let mutable = Impl::all_for_type(sema.db, wrapper.clone())
            .into_iter()
            .filter_map(|implementation| implementation.trait_ref(sema.db))
            .map(|reference| reference.trait_())
            .any(|trait_| {
                crate::definition::builtin_path(sema.db, ModuleDef::Trait(trait_)).as_deref()
                    == Some("ops::deref::DerefMut")
                    && wrapper.impls_trait(sema.db, trait_, &[])
            });
        if !mutable {
            return Ok(Answer::Holds(false));
        }
        sema.type_of_expr(&lhs).ok_or(Reason::UnknownType)?.original
    };
    let rhs = extraction::ungroup(assignment.rhs().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let Some((function, source_value)) = clone_call(sema, &rhs)? else {
        return Ok(Answer::Holds(false));
    };
    if function.name(sema.db).as_str() != "clone"
        || !crate::definition::builtin_trait_method(sema.db, function, "clone::Clone")
    {
        return Ok(Answer::Holds(false));
    }
    let source_value = extraction::ungroup(source_value).ok_or(Reason::NoNode)?;
    let source_value = match source_value {
        ast::Expr::RefExpr(reference) if reference.mut_token().is_none() => {
            extraction::ungroup(reference.expr().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?
        },
        expression => expression,
    };
    let source_local = path_local(sema, &source_value).ok_or(Reason::Unresolved)?;
    if !source_local.is_param(sema.db) || source_local == destination {
        return Ok(Answer::Holds(false));
    }
    let source_type = source_local.ty(sema.db);
    if source_type != payload || payload.contains_unknown() {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(has_explicit_clone_from(sema, payload)))
}

/// Confirms a standard formatted String clone assigned to an initialized mutable String.
pub fn formatted(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let assignment = node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let lhs = extraction::ungroup(assignment.lhs().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let destination = path_local(sema, &lhs).ok_or(Reason::Unresolved)?;
    if !destination.is_mut(sema.db) || !string_type(sema, destination.ty(sema.db)) {
        return Ok(Answer::Holds(false));
    }
    if !initialized_destination(sema, destination) {
        return Ok(Answer::Holds(false));
    }
    let rhs = extraction::ungroup(assignment.rhs().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let Some((function, source_expr)) = clone_call(sema, &rhs)? else {
        return Ok(Answer::Holds(false));
    };
    let expected = match function.name(sema.db).as_str() {
        "clone" => "clone::Clone",
        "to_owned" => "borrow::ToOwned",
        _ => return Ok(Answer::Holds(false)),
    };
    if !crate::definition::builtin_trait_method(sema.db, function, expected) {
        return Ok(Answer::Holds(false));
    }
    let source_expr = extraction::ungroup(source_expr).ok_or(Reason::NoNode)?;
    let source_expr = match source_expr {
        ast::Expr::RefExpr(reference) if reference.mut_token().is_none() => {
            extraction::ungroup(reference.expr().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?
        },
        expression => expression,
    };
    let ast::Expr::MacroExpr(macro_expr) = source_expr else {
        return Ok(Answer::Holds(false));
    };
    let call = macro_expr.macro_call().ok_or(Reason::NoNode)?;
    let item = crate::macro_scope::written_macro(sema, &call).ok_or(Reason::Unresolved)?;
    if item.name(sema.db).as_str() != "format"
        || !item.module(sema.db).krate(sema.db).is_builtin(sema.db)
    {
        return Ok(Answer::Holds(false));
    }
    let result = sema
        .type_of_expr(&ast::Expr::MacroExpr(macro_expr))
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    Ok(Answer::Holds(string_type(sema, result)))
}

fn string_type<'db>(sema: &Sema<'db>, ty: ra_ap_hir::Type<'db>) -> bool {
    ty.as_adt().is_some_and(|adt| {
        crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
            == Some("string::String")
    })
}

fn initialized_destination<'db>(sema: &Sema<'db>, destination: Local<'db>) -> bool {
    if destination.is_param(sema.db) {
        return true;
    }
    let mut sources = destination.sources(sema.db).into_iter();
    let Some(binding) = sources.next().and_then(|source| source.into_ident_pat()) else {
        return false;
    };
    if sources.next().is_some() {
        return false;
    }
    binding
        .syntax()
        .ancestors()
        .find_map(ast::LetStmt::cast)
        .is_some_and(|statement| statement.initializer().is_some())
}

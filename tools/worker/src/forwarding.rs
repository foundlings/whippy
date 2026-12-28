//! Function item and adjustment evidence for directly forwarding closures.
use ra_ap_hir::{
    Adt, AsAssocItem, Function, GenericDef, HirFileId, ModuleDef, PathResolution, Semantics,
    StructKind, Type,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{HasArgList, HasAttrs},
};
use whippy_evidence::{Answer, ForwardingModel, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub(crate) fn ungroup(mut expression: ast::Expr) -> Result<ast::Expr, Reason> {
    while let ast::Expr::ParenExpr(group) = expression {
        expression = group.expr().ok_or(Reason::NoNode)?;
    }
    Ok(expression)
}

pub(crate) fn safe_function(
    sema: &Sema<'_>,
    function: Function,
) -> Result<Option<ast::Fn>, Reason> {
    let db = sema.db;
    if function.is_unsafe(db) || function.is_async(db) || function.is_varargs(db) {
        return Ok(None);
    }
    let source = sema.source(function).ok_or(Reason::NoNode)?;
    Ok((matches!(source.file_id, HirFileId::FileId(_))
        && source.value.abi().is_none()
        && !source.value.attrs().any(|attr| {
            attr.syntax().descendants_with_tokens().any(|element| {
                element
                    .as_token()
                    .is_some_and(|token| matches!(token.text(), "track_caller" | "target_feature"))
            })
        }))
    .then_some(source.value))
}

fn written_callable(sema: &Sema<'_>, definition: PathResolution<'_>) -> Result<bool, Reason> {
    let db = sema.db;
    if let PathResolution::Def(ModuleDef::Function(function)) = definition {
        return safe_function(sema, function).map(|source| source.is_some());
    }
    if let PathResolution::Def(ModuleDef::Adt(Adt::Struct(item))) = definition {
        let source = sema.source(item).ok_or(Reason::NoNode)?;
        return Ok(
            item.kind(db) == StructKind::Tuple && matches!(source.file_id, HirFileId::FileId(_))
        );
    }
    if let PathResolution::Def(ModuleDef::EnumVariant(item)) = definition {
        let source = sema.source(item).ok_or(Reason::NoNode)?;
        return Ok(
            item.kind(db) == StructKind::Tuple && matches!(source.file_id, HirFileId::FileId(_))
        );
    }
    Ok(false)
}

pub(crate) fn stable_type<'db>(sema: &Sema<'db>, ty: &Type<'db>) -> bool {
    if ty.contains_unknown() || !ty.generic_params(sema.db).is_empty() {
        return false;
    }
    // The public callable signature erases regions. Avoid concluding that
    // matching erased types also match higher-ranked or early-bound lifetimes.
    let mut stable = true;
    ty.walk(sema.db, |part| {
        stable &= !part.is_reference()
            && part
                .as_adt()
                .is_none_or(|adt| GenericDef::Adt(adt).lifetime_params(sema.db).is_empty());
    });
    stable
}

fn unchanged(sema: &Sema<'_>, expression: &ast::Expr) -> Result<bool, Reason> {
    let info = sema.type_of_expr(expression).ok_or(Reason::UnknownType)?;
    Ok(stable_type(sema, &info.original)
        && info
            .adjusted
            .as_ref()
            .is_none_or(|adjusted| *adjusted == info.original))
}

// Elided input lifetimes are independent. Check the written signature because
// the inferred argument types alone cannot distinguish a fixed lifetime.
fn independent_inputs(
    sema: &Sema<'_>,
    definition: PathResolution<'_>,
    call: &ast::CallExpr,
    closure: &ast::ClosureExpr,
    model: ForwardingModel,
) -> Result<bool, Reason> {
    let PathResolution::Def(ModuleDef::Function(function)) = definition else {
        return Ok(false);
    };
    if function.as_assoc_item(sema.db).is_some() {
        return Ok(false);
    }
    let source = sema.source(function).ok_or(Reason::NoNode)?.value;
    let generic = !GenericDef::Function(function).params(sema.db).is_empty();
    if generic
        && (model != ForwardingModel::Clippy
            || !crate::forwarding_regions::mixed_inputs(sema, &source, closure)?)
    {
        return Ok(false);
    }
    let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
    for param in source.param_list().ok_or(Reason::NoNode)?.params() {
        let Some(ast::Type::RefType(reference)) = param.ty() else {
            return Ok(false);
        };
        if (!generic && reference.lifetime().is_some()) || reference.mut_token().is_some() {
            return Ok(false);
        }
        let Some(argument) = args.next() else {
            return Ok(false);
        };
        let info = sema
            .type_of_expr(&ungroup(argument)?)
            .ok_or(Reason::UnknownType)?;
        if info
            .adjusted
            .as_ref()
            .is_some_and(|ty| *ty != info.original)
            || info.original.is_mutable_reference()
            || !info
                .original
                .as_reference_inner()
                .is_some_and(|ty| stable_type(sema, &ty))
        {
            return Ok(false);
        }
    }
    Ok(args.next().is_none())
}

fn stateless_local<'db>(sema: &Sema<'db>, local: ra_ap_hir::Local<'db>) -> Result<bool, Reason> {
    let db = sema.db;
    let Some(init) = crate::constant::initializer(sema, local) else {
        return Ok(false);
    };
    if !matches!(sema.hir_file_for(init.syntax()), HirFileId::FileId(_)) {
        return Ok(false);
    }
    let ty = local.ty(db);
    let init = ungroup(init)?;
    if let ast::Expr::ClosureExpr(closure) = init {
        return Ok(closure.async_token().is_none()
            && ty
                .as_closure()
                .is_some_and(|inner| inner.captured_items(db).is_empty()));
    }
    let ast::Expr::PathExpr(path) = init else {
        return Ok(false);
    };
    let Some(PathResolution::Def(ModuleDef::Function(function))) =
        sema.resolve_path(&path.path().ok_or(Reason::NoNode)?)
    else {
        return Ok(false);
    };
    // Coercion to an unsafe pointer can change call safety even for a safe initializer.
    Ok(safe_function(sema, function)?.is_some() && ty == function.fn_ptr_type(db))
}

// A borrow of the callable can replace the wrapper for these consumers.
// Neither retains the callback past the call, even across repeated iterations.
fn immediate_consumer(
    sema: &Sema<'_>,
    wrapper: &ast::ClosureExpr,
    arity: usize,
) -> Result<bool, Reason> {
    use crate::definition;
    use whippy_evidence::{Definition, Origin, Owner};

    let Some(call) = wrapper
        .syntax()
        .parent()
        .and_then(ast::ArgList::cast)
        .and_then(|args| args.syntax().parent())
        .and_then(ast::MethodCallExpr::cast)
    else {
        return Ok(false);
    };
    let name = call.name_ref().ok_or(Reason::NoNode)?;
    match (arity, name.text()) {
        (1, "map") => Ok(
            matches!(definition::method(sema, &call).ok_or(Reason::Unresolved)?,
            Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, .. }
            if path == "option::Option"),
        ),
        (1, "for_each") | (2, "reduce") => Ok(definition::builtin_trait_method(
            sema.db,
            sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?,
            "iter::traits::iterator::Iterator",
        )),
        _ => Ok(false),
    }
}

// Check the callable itself against the actual argument tuple. A successful
// call through Deref does not imply that borrowing the wrapper would work.
fn generic_callback<'db>(
    sema: &Sema<'db>,
    ty: &Type<'db>,
    tuple: Type<'db>,
    kind: ra_ap_hir::CaptureKind,
) -> Result<bool, Reason> {
    let db = sema.db;
    let Some(parameter) = ty.strip_references().as_type_param(db) else {
        return Ok(false);
    };
    let item = if kind == ra_ap_hir::CaptureKind::MutableRef {
        ra_ap_hir::LangItem::FnMut
    } else {
        ra_ap_hir::LangItem::Fn
    };
    let callable = ra_ap_hir::Trait::lang(db, parameter.module(db).krate(db), item)
        .ok_or(Reason::Unresolved)?;
    Ok(ty.impls_trait(db, callable, &[tuple]))
}

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    model: ForwardingModel,
) -> Result<Answer, Reason> {
    let closure = crate::answer::node::<ast::ClosureExpr>(source, span).ok_or(Reason::NoNode)?;
    let body = ungroup(closure.body().ok_or(Reason::NoNode)?)?;
    if let ast::Expr::MacroExpr(invocation) = &body {
        let call = invocation.macro_call().ok_or(Reason::NoNode)?;
        let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
        let db = sema.db;
        let krate = item.module(db).krate(db);
        return Ok(Answer::Holds(
            krate.is_builtin(db)
                && krate
                    .display_name(db)
                    .is_some_and(|name| name.canonical_name().as_str() == "alloc")
                && item.name(db).as_str() == "vec"
                && unchanged(sema, &body)?,
        ));
    }
    let ast::Expr::CallExpr(call) = &body else {
        return Err(Reason::NoNode);
    };
    let callee = ungroup(call.expr().ok_or(Reason::NoNode)?)?;
    let ast::Expr::PathExpr(path) = &callee else {
        return Err(Reason::NoNode);
    };
    let path = path.path().ok_or(Reason::NoNode)?;
    let definition = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    // Immediately called closures are only checked for direct function items.
    if !matches!(definition, PathResolution::Def(ModuleDef::Function(_)))
        && closure
            .syntax()
            .ancestors()
            .skip(1)
            .find(|node| !ast::ParenExpr::can_cast(node.kind()))
            .is_some_and(|node| ast::CallExpr::can_cast(node.kind()))
    {
        return Ok(Answer::Holds(false));
    }
    let expected_capture = if let PathResolution::Local(local) = definition {
        Some(local)
    } else {
        if !written_callable(sema, definition)? || !unchanged(sema, &callee)? {
            return Ok(Answer::Holds(false));
        }
        None
    };

    let output = sema.type_of_expr(&body).ok_or(Reason::UnknownType)?;
    let reduction = expected_capture.is_some()
        && call.arg_list().ok_or(Reason::NoNode)?.args().count() == 2
        && immediate_consumer(sema, &closure, 2)?;
    // A bare type parameter is safe here only when both inputs and the
    // output are that same item, without adjustments on any of them.
    let generic_item = reduction && output.original.as_type_param(sema.db).is_some();
    let borrowed_output = expected_capture.is_some()
        && output.original.is_reference()
        && call
            .arg_list()
            .ok_or(Reason::NoNode)?
            .args()
            .next()
            .is_none();
    if output.has_adjustment()
        || output.original.is_never()
        || (!generic_item
            && !borrowed_output
            && !stable_type(sema, &output.original)
            && !(call
                .arg_list()
                .ok_or(Reason::NoNode)?
                .args()
                .next()
                .is_none()
                && crate::static_fallback::proven(sema, &closure, definition, &output.original)?))
    {
        return Ok(Answer::Holds(false));
    }
    for argument in call.arg_list().ok_or(Reason::NoNode)?.args() {
        if reduction {
            let info = sema
                .type_of_expr(&ungroup(argument)?)
                .ok_or(Reason::UnknownType)?;
            if info.has_adjustment() || info.original != output.original {
                return Ok(Answer::Holds(false));
            }
        } else if !unchanged(sema, &ungroup(argument)?)? {
            if !independent_inputs(sema, definition, call, &closure, model)? {
                return Ok(Answer::Holds(false));
            }
            break;
        }
    }
    let wrapper = ast::Expr::ClosureExpr(closure);
    let info = sema.type_of_expr(&wrapper).ok_or(Reason::UnknownType)?;
    let outer = info.original.as_closure().ok_or(Reason::UnknownType)?;
    let captures = outer.captured_items(sema.db);
    let Some(local) = expected_capture else {
        return Ok(Answer::Holds(captures.is_empty()));
    };
    let [capture] = captures.as_slice() else {
        return Ok(Answer::Holds(false));
    };
    if capture.local() != local || capture.has_field_projections() {
        return Ok(Answer::Holds(false));
    }
    if !borrowed_output && !generic_item && stateless_local(sema, local)? {
        return Ok(Answer::Holds(true));
    }
    let ast::Expr::ClosureExpr(wrapper) = wrapper else {
        return Err(Reason::NoNode);
    };
    if !matches!(
        capture.kind(),
        ra_ap_hir::CaptureKind::SharedRef | ra_ap_hir::CaptureKind::MutableRef
    ) || wrapper.move_token().is_some()
    {
        return Ok(Answer::Holds(false));
    }
    let ty = local.ty(sema.db);
    if reduction {
        let item = output.original;
        let tuple = Type::new_tuple(sema.db, [item.clone(), item]);
        return generic_callback(sema, &ty, tuple, capture.kind()).map(Answer::Holds);
    }
    let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
    let Some(argument) = args.next() else {
        return crate::nullary_consumer::accepts(
            sema,
            &wrapper,
            &ty,
            capture.kind(),
            &output.original,
            model,
        )
        .map(Answer::Holds);
    };
    if args.next().is_some() {
        return Ok(Answer::Holds(false));
    }
    if model == ForwardingModel::Clippy
        && capture.kind() == ra_ap_hir::CaptureKind::SharedRef
        && crate::forwarding_deref::lazy_map(sema, &wrapper, &ty, &argument, &output.original)?
    {
        return Ok(Answer::Holds(true));
    }
    if !immediate_consumer(sema, &wrapper, 1)? {
        return Ok(Answer::Holds(false));
    }
    if ty.as_closure().is_some() {
        return Ok(Answer::Holds(true));
    }
    let argument = sema
        .type_of_expr(&argument)
        .ok_or(Reason::UnknownType)?
        .original;
    generic_callback(
        sema,
        &ty,
        Type::new_tuple(sema.db, [argument]),
        capture.kind(),
    )
    .map(Answer::Holds)
}

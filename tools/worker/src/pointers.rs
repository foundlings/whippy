//! Resolve directly written pointer operations against standard item identities.
use ra_ap_hir::{
    Adjust, AsAssocItem, AssocItemContainer, AutoBorrow, ModuleDef, Mutability, PathResolution,
    Semantics, Type,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{HasArgList, HasGenericArgs},
};
use whippy_evidence::{Answer, PointerCheck, Reason, Span};

type Semantic<'db> = Semantics<'db, RootDatabase>;

pub fn answer(
    sema: &Semantic<'_>,
    source: &SourceFile,
    span: Span,
    check: PointerCheck,
) -> Result<Answer, Reason> {
    if check == PointerCheck::AsmMacroInput {
        return asm_macro_input(sema, source, span).map(Answer::Holds);
    }
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let holds = match (check, expression) {
        (PointerCheck::NullComparison, ast::Expr::BinExpr(binary)) => {
            is_null(sema, binary.lhs().ok_or(Reason::NoNode)?)
                != is_null(sema, binary.rhs().ok_or(Reason::NoNode)?)
        },
        (PointerCheck::PointerEquality, ast::Expr::BinExpr(binary)) => {
            pointer_equality(sema, &binary)?
        },
        (PointerCheck::FunctionItemOperand, ast::Expr::PathExpr(callee)) => {
            let path = callee.path().ok_or(Reason::NoNode)?;
            matches!(
                sema.resolve_path(&path).ok_or(Reason::Unresolved)?,
                PathResolution::Def(ModuleDef::Function(_))
            )
        },
        (PointerCheck::MutableReferenceOperand, expression) => {
            let (_, kind) = ty(sema, &expression)?
                .as_reference()
                .ok_or(Reason::UnknownType)?;
            kind == Mutability::Mut
        },
        (PointerCheck::RawPointerOperand, expression) => ty(sema, &expression)?.is_raw_ptr(),
        (PointerCheck::AnyPointerOperand, expression) => {
            let ty = sema
                .type_of_expr(&expression)
                .ok_or(Reason::UnknownType)?
                .original;
            ty.is_raw_ptr() || ty.is_reference() || ty.is_fn()
        },
        (PointerCheck::OffsetCast, ast::Expr::MethodCallExpr(call)) => offset_cast(sema, &call)?,
        (PointerCheck::PointerOffsetLiteral, ast::Expr::MethodCallExpr(call)) => {
            pointer_offset_literal(sema, &call)?
        },
        (PointerCheck::ZeroSizedOffset, ast::Expr::MethodCallExpr(call)) => {
            zero_sized(sema, &call)?
        },
        (PointerCheck::WrittenReferenceCast, ast::Expr::CastExpr(cast)) => {
            let input = ty(sema, &cast.expr().ok_or(Reason::NoNode)?)?;
            let output = ty(sema, &ast::Expr::CastExpr(cast))?;
            match (input.as_reference(), output.remove_raw_ptr()) {
                (Some((referent, _)), Some(pointee)) => referent == pointee,
                _ => false,
            }
        },
        (PointerCheck::ImplicitRawBorrow, expression @ ast::Expr::RefExpr(_)) => {
            implicit_raw_pointer(sema, expression, Type::is_raw_ptr)?
        },
        (PointerCheck::SameMutabilityCast, ast::Expr::CastExpr(cast)) => {
            crate::ptr_as_ptr::check(sema, cast)?
        },
        (PointerCheck::StandardAsPtrCastMut, ast::Expr::CastExpr(cast)) => {
            standard_as_ptr_cast_mut(sema, &cast)?
        },
        (PointerCheck::PointerConstnessCast, ast::Expr::CastExpr(cast)) => {
            pointer_constness_cast(sema, &cast)?
        },
        (PointerCheck::NullPointerConstnessCast, ast::Expr::CastExpr(cast)) => {
            null_pointer_constness_cast(sema, &cast)?
        },
        (PointerCheck::NullPointerConstnessCast, ast::Expr::MethodCallExpr(call)) => {
            null_pointer_constness_method(sema, &call)?
        },
        (PointerCheck::RedundantCast, ast::Expr::CastExpr(cast)) => {
            crate::redundant_raw_pointer_cast::check(sema, cast)?
        },
        (PointerCheck::RawSliceCast, ast::Expr::CastExpr(cast)) => explicit_slice(sema, cast)?,
        (PointerCheck::RawSliceCast, ast::Expr::CallExpr(call)) => implicit_slice(sema, call)?,
        (PointerCheck::ReferenceSize, ast::Expr::CallExpr(call)) => reference_size(sema, &call)?,
        (PointerCheck::ByteCount, expression) => byte_count(sema, expression)?,
        (PointerCheck::PointeeTransmute, ast::Expr::CallExpr(call))
        | (PointerCheck::UnsoundCollectionTransmute, ast::Expr::CallExpr(call))
        | (PointerCheck::EagerTransmute, ast::Expr::CallExpr(call))
        | (PointerCheck::WrongTransmute, ast::Expr::CallExpr(call))
        | (PointerCheck::UselessTransmute, ast::Expr::CallExpr(call))
        | (PointerCheck::MissingTransmuteAnnotations, ast::Expr::CallExpr(call))
        | (PointerCheck::TransmuteIntToNonZero, ast::Expr::CallExpr(call))
        | (PointerCheck::TransmuteIntToBool, ast::Expr::CallExpr(call)) => {
            transmute(sema, &call, check)?
        },
        (PointerCheck::SliceElementSizeTransmute, ast::Expr::CastExpr(cast)) => {
            slice_element_size(sema, cast)?
        },
        (PointerCheck::NullReferenceTransmute, ast::Expr::CallExpr(call)) => {
            null_transmute(sema, &call, false)?
        },
        (PointerCheck::NullFunctionTransmute, ast::Expr::CallExpr(call)) => {
            null_transmute(sema, &call, true)?
        },
        (PointerCheck::PointerReferenceTransmute, ast::Expr::CallExpr(call)) => {
            return crate::wrapped_pointer::answer(sema, &call);
        },
        (PointerCheck::RawPointerPairTransmute, ast::Expr::CallExpr(call)) => {
            crate::pointer_pairs::raw(sema, &call)?
        },
        (PointerCheck::ReferencePairTransmute, ast::Expr::CallExpr(call)) => {
            crate::pointer_pairs::reference(sema, &call)?
        },
        (PointerCheck::BytesStringTransmute, ast::Expr::CallExpr(call)) => {
            bytes_string(sema, &call)?
        },
        (PointerCheck::PointerCastTransmute, ast::Expr::CallExpr(call)) => {
            transmute_types(sema, &call, |input, output| {
                input.is_fn() && (output.is_raw_ptr() || output.is_int_or_uint())
                    || input.is_raw_ptr() && output.is_int_or_uint()
            })?
        },
        (PointerCheck::PointerDerivedSwap, ast::Expr::CallExpr(call)) => pointer_swap(sema, &call)?,
        _ => return Err(Reason::NoNode),
    };
    Ok(Answer::Holds(holds))
}

fn asm_macro_input(sema: &Semantic<'_>, source: &SourceFile, span: Span) -> Result<bool, Reason> {
    let range = ra_ap_syntax::TextRange::new(span.start.into(), span.end.into());
    let call = source
        .syntax()
        .covering_element(range)
        .ancestors()
        .find_map(ast::MacroCall::cast);
    let Some(call) = call else {
        return Ok(false);
    };
    let Some(macro_) = sema.resolve_macro_call(&call) else {
        return Ok(false);
    };
    let db = sema.db;
    let krate = macro_.module(db).krate(db);
    if !krate.is_builtin(db) || macro_.name(db).as_str() != "asm" {
        return Ok(false);
    }
    let pointer = crate::macro_operand::written_operand(sema, source, span, |expression| {
        let ty = sema.type_of_expr(&expression)?.original;
        Some(ty.is_raw_ptr() || ty.is_reference() || ty.is_fn())
    });
    Ok(pointer == Some(true))
}

pub(crate) fn standard_transmute<'db>(
    sema: &Semantic<'db>,
    call: &ast::CallExpr,
) -> Result<Option<(ast::Expr, Type<'db>)>, Reason> {
    if builtin(sema, call).as_deref() != Some("intrinsics::transmute") {
        return Ok(None);
    }
    let argument = sole_argument(call.arg_list())?;
    let output = ty(sema, &ast::Expr::CallExpr(call.clone()))?;
    Ok(Some((argument, output)))
}

fn transmute_types(
    sema: &Semantic<'_>,
    call: &ast::CallExpr,
    predicate: impl FnOnce(&Type<'_>, &Type<'_>) -> bool,
) -> Result<bool, Reason> {
    let Some((argument, output)) = standard_transmute(sema, call)? else {
        return Ok(false);
    };
    let input = sema
        .type_of_expr(&argument)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    Ok(!input.contains_unknown() && predicate(&input, &output))
}

fn null_expression(
    sema: &Semantic<'_>,
    expression: &ast::Expr,
    depth: u8,
    function: bool,
) -> Result<bool, Reason> {
    let Some(next) = depth.checked_sub(1) else {
        return Ok(false);
    };
    match ungroup(expression.clone()) {
        Some(ast::Expr::Literal(literal)) => {
            let value = literal.token().text().replace('_', "");
            Ok([
                "0", "0u8", "0u16", "0u32", "0u64", "0u128", "0usize", "0i8", "0i16", "0i32",
                "0i64", "0i128", "0isize", "0x0", "0b0", "0o0",
            ]
            .contains(&value.as_str()))
        },
        Some(ast::Expr::CastExpr(cast)) => {
            let inner = cast.expr().ok_or(Reason::NoNode)?;
            let input = sema
                .type_of_expr(&inner)
                .ok_or(Reason::UnknownType)?
                .original;
            if !function && input.is_raw_ptr() {
                return Ok(false);
            }
            null_expression(sema, &inner, next, function)
        },
        Some(ast::Expr::PathExpr(path)) => {
            let Some(path) = path.path() else {
                return Err(Reason::NoNode);
            };
            match sema.resolve_path(&path) {
                Some(PathResolution::Def(ModuleDef::Const(constant))) => {
                    if zero_integer_constant(sema, constant) {
                        return Ok(true);
                    }
                    let Some(source) = sema.source(constant) else {
                        return Ok(false);
                    };
                    let Some(body) = source.value.body() else {
                        return Ok(false);
                    };
                    null_expression(sema, &body, next, function)
                },
                Some(_) | None => Ok(false),
            }
        },
        Some(ast::Expr::CallExpr(call)) => match builtin(sema, &call).as_deref() {
            Some("ptr::null" | "ptr::null_mut") => Ok(true),
            Some("ptr::without_provenance" | "ptr::without_provenance_mut") => {
                let Some(value) = call.arg_list().and_then(|list| list.args().next()) else {
                    return Err(Reason::NoNode);
                };
                null_expression(sema, &value, next, function)
            },
            _ => Ok(false),
        },
        Some(ast::Expr::BlockExpr(block)) => match block.tail_expr() {
            Some(inner) => null_expression(sema, &inner, next, function),
            None => Ok(false),
        },
        Some(_) | None => Ok(false),
    }
}

fn zero_integer_constant(sema: &Semantic<'_>, constant: ra_ap_hir::Const) -> bool {
    let Some(name) = constant.name(sema.db) else {
        return false;
    };
    if name.as_str() != "MIN" {
        return false;
    }
    let Some(item) = constant.as_assoc_item(sema.db) else {
        return false;
    };
    let AssocItemContainer::Impl(implementation) = item.container(sema.db) else {
        return false;
    };
    let owner = implementation.self_ty(sema.db);
    constant.module(sema.db).krate(sema.db).is_builtin(sema.db)
        && implementation.trait_(sema.db).is_none()
        && owner
            .as_builtin()
            .is_some_and(|primitive| primitive.is_uint())
}

fn null_transmute(
    sema: &Semantic<'_>,
    call: &ast::CallExpr,
    function: bool,
) -> Result<bool, Reason> {
    let Some((argument, output)) = standard_transmute(sema, call)? else {
        return Ok(false);
    };
    Ok(null_expression(sema, &argument, 16, function)?
        && if function {
            output.is_fn()
        } else {
            output.as_reference().is_some()
        })
}

fn slice_element_size(sema: &Semantic<'_>, cast: ast::CastExpr) -> Result<bool, Reason> {
    let mut source = cast.expr().ok_or(Reason::NoNode)?;
    let output = ty(sema, &ast::Expr::CastExpr(cast))?;
    let input = loop {
        let value = ungroup(source).ok_or(Reason::NoNode)?;
        if let ast::Expr::BlockExpr(block) = &value
            && let Some(tail) = block.tail_expr()
        {
            source = tail;
            continue;
        }
        let current = ty(sema, &value)?;
        if let ast::Expr::CastExpr(inner) = &value
            && let Some(previous) = inner.expr()
            && raw_slice(&ty(sema, &previous)?)
        {
            source = previous;
            continue;
        }
        break current;
    };
    let Some(from_element) = input.remove_raw_ptr().and_then(|ty| ty.as_slice()) else {
        return Ok(false);
    };
    let Some(to_element) = output.remove_raw_ptr().and_then(|ty| ty.as_slice()) else {
        return Ok(false);
    };
    #[expect(
        clippy::map_err_ignore,
        reason = "layout failures share one fail-closed evidence reason"
    )]
    let from_size = from_element
        .layout(sema.db)
        .map_err(|_| Reason::UnknownLayout)?
        .size();
    #[expect(
        clippy::map_err_ignore,
        reason = "layout failures share one fail-closed evidence reason"
    )]
    let to_size = to_element
        .layout(sema.db)
        .map_err(|_| Reason::UnknownLayout)?
        .size();
    Ok(from_size != 0 && to_size != 0 && from_size != to_size)
}

fn bytes_string(sema: &Semantic<'_>, call: &ast::CallExpr) -> Result<bool, Reason> {
    let Some((argument, output)) = standard_transmute(sema, call)? else {
        return Ok(false);
    };
    let input = sema
        .type_of_expr(&argument)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    Ok(is_bytes_to_string(&input, &output))
}

pub(crate) fn is_bytes_to_string(input: &Type<'_>, output: &Type<'_>) -> bool {
    let Some((element, from_mutability)) = input.as_reference() else {
        return false;
    };
    let Some((target, to_mutability)) = output.as_reference() else {
        return false;
    };
    element.as_slice().is_some_and(|item| {
        item.as_builtin()
            .is_some_and(|builtin| builtin.name().as_str() == "u8")
    }) && target.is_str()
        && from_mutability == to_mutability
}

fn pointer_swap(sema: &Semantic<'_>, call: &ast::CallExpr) -> Result<bool, Reason> {
    if !builtin(sema, call).is_some_and(|path| path.ends_with("mem::swap")) {
        return Ok(false);
    }
    let arguments: Vec<_> = call.arg_list().ok_or(Reason::NoNode)?.args().collect();
    if arguments.len() != 2 {
        return Ok(false);
    }
    Ok(arguments.iter().any(|argument| {
        let Some(ast::Expr::RefExpr(borrow)) = ungroup(argument.clone()) else {
            return false;
        };
        if borrow.mut_token().is_none() || borrow.raw_token().is_some() {
            return false;
        }
        let Some(ast::Expr::PrefixExpr(deref)) = borrow.expr().and_then(ungroup) else {
            return false;
        };
        deref.op_kind() == Some(ast::UnaryOp::Deref)
            && deref
                .expr()
                .and_then(|value| sema.type_of_expr(&value))
                .is_some_and(|info| info.original.is_raw_ptr())
    }))
}

pub(crate) fn ungroup(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(group) = expression {
        expression = group.expr()?;
    }
    Some(expression)
}

fn ty<'db>(sema: &Semantic<'db>, expression: &ast::Expr) -> Result<Type<'db>, Reason> {
    let ty = sema
        .type_of_expr(expression)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(ty)
}

fn path(call: &ast::CallExpr) -> Option<ast::Path> {
    let ast::Expr::PathExpr(callee) = ungroup(call.expr()?)? else {
        return None;
    };
    callee.path()
}

fn builtin(sema: &Semantic<'_>, call: &ast::CallExpr) -> Option<String> {
    let PathResolution::Def(ModuleDef::Function(function)) = sema.resolve_path(&path(call)?)?
    else {
        return None;
    };
    crate::definition::builtin_path(sema.db, ModuleDef::Function(function))
}

fn builtin_method(sema: &Semantic<'_>, call: &ast::MethodCallExpr) -> bool {
    sema.resolve_method_call(call)
        .is_some_and(|method| method.module(sema.db).krate(sema.db).is_builtin(sema.db))
}

fn is_null(sema: &Semantic<'_>, expression: ast::Expr) -> bool {
    let Some(ast::Expr::CallExpr(call)) = ungroup(expression) else {
        return false;
    };
    matches!(
        builtin(sema, &call).as_deref(),
        Some("ptr::null" | "ptr::null_mut")
    )
}

pub(crate) fn inferred_null_mutability(
    sema: &Semantic<'_>,
    operand: ast::Expr,
) -> Option<Mutability> {
    let ast::Expr::CallExpr(call) = ungroup(operand)? else {
        return None;
    };
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    if let Some(arguments) = path(&call)?.segment()?.generic_arg_list() {
        let mut args = arguments.generic_args();
        let ast::GenericArg::TypeArg(argument) = args.next()? else {
            return None;
        };
        if !matches!(argument.ty(), Some(ast::Type::InferType(_))) || args.next().is_some() {
            return None;
        }
    }
    match builtin(sema, &call)?.as_str() {
        "ptr::null" => Some(Mutability::Shared),
        "ptr::null_mut" => Some(Mutability::Mut),
        _ => None,
    }
}

fn integer(ty: &Type<'_>, expected: &str) -> bool {
    ty.as_builtin()
        .is_some_and(|builtin| builtin.name().as_str() == expected)
}

fn peel_usize_cast(sema: &Semantic<'_>, value: &ast::Expr) -> Option<ast::Expr> {
    let ast::Expr::CastExpr(cast) = value else {
        return None;
    };
    let info = sema.type_of_expr(value)?;
    integer(&info.original, "usize")
        .then(|| ungroup(cast.expr()?))
        .flatten()
}

fn redundant_pointer_cast(
    sema: &Semantic<'_>,
    value: ast::Expr,
    target: &Type<'_>,
) -> Result<bool, Reason> {
    let ast::Expr::CastExpr(cast) = value else {
        return Ok(false);
    };
    let Some(target) = target.remove_raw_ptr() else {
        return Ok(false);
    };
    let inner = ty(sema, &cast.expr().ok_or(Reason::NoNode)?)?;
    Ok(inner
        .remove_raw_ptr()
        .or_else(|| inner.as_reference().map(|(ty, _)| ty))
        .is_some_and(|pointee| pointee == target))
}

fn pointer_equality(sema: &Semantic<'_>, binary: &ast::BinExpr) -> Result<bool, Reason> {
    let left = ungroup(binary.lhs().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let right = ungroup(binary.rhs().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let (left, right, integers) =
        match (peel_usize_cast(sema, &left), peel_usize_cast(sema, &right)) {
            (Some(left), Some(right)) => (left, right, true),
            _ => (left, right, false),
        };
    let (left_ty, right_ty) = (ty(sema, &left)?, ty(sema, &right)?);
    Ok(left_ty.is_raw_ptr()
        && right_ty.is_raw_ptr()
        && (integers
            || redundant_pointer_cast(sema, left, &left_ty)?
            || redundant_pointer_cast(sema, right, &right_ty)?))
}

fn offset_cast(sema: &Semantic<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let adjusted = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    if !adjusted.is_raw_ptr() || !builtin_method(sema, call) {
        return Ok(false);
    }
    let argument = sole_argument(call.arg_list())?;
    let Some(ast::Expr::CastExpr(cast)) = ungroup(argument) else {
        return Ok(false);
    };
    let input = cast.expr().ok_or(Reason::NoNode)?;
    Ok(integer(&ty(sema, &input)?, "usize") && integer(&ty(sema, &cast.into())?, "isize"))
}

fn pointer_offset_literal(sema: &Semantic<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    if !matches!(
        call.name_ref().as_ref().map(|name| name.text()),
        Some("offset" | "wrapping_offset")
    ) || !builtin_method(sema, call)
    {
        return Ok(false);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let adjusted = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    if !adjusted.is_raw_ptr() {
        return Ok(false);
    }
    let argument = sole_argument(call.arg_list())?;
    Ok(written_integer_literal(argument))
}

fn written_integer_literal(expression: ast::Expr) -> bool {
    let Some(mut expression) = ungroup(expression) else {
        return false;
    };
    if let ast::Expr::PrefixExpr(prefix) = &expression {
        if prefix.op_kind() != Some(ast::UnaryOp::Neg) {
            return false;
        }
        let Some(inner) = prefix.expr().and_then(ungroup) else {
            return false;
        };
        expression = inner;
    }
    matches!(expression, ast::Expr::Literal(literal) if matches!(literal.kind(), ast::LiteralKind::IntNumber(_)))
}

fn zero_sized(sema: &Semantic<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    if !builtin_method(sema, call) {
        return Ok(false);
    }
    let receiver = ty(sema, &call.receiver().ok_or(Reason::NoNode)?)?;
    let pointee = receiver.remove_raw_ptr().or_else(|| {
        let def = ModuleDef::Adt(receiver.as_adt()?);
        match crate::definition::builtin_path(sema.db, def)?.as_str() {
            "ptr::non_null::NonNull" => receiver.type_arguments().next(),
            _ => None,
        }
    });
    let Some(pointee) = pointee else {
        return Ok(false);
    };
    if pointee.is_str() || pointee.as_slice().is_some() || pointee.as_dyn_trait().is_some() {
        return Ok(false);
    }
    #[expect(
        clippy::map_err_ignore,
        reason = "layout failures share one fail-closed evidence reason"
    )]
    let layout = pointee.layout(sema.db).map_err(|_| Reason::UnknownLayout)?;
    Ok(layout.size() == 0)
}

fn raw_slice(ty: &Type<'_>) -> bool {
    ty.remove_raw_ptr()
        .is_some_and(|pointee| pointee.as_slice().is_some())
}

fn slice_constructor(sema: &Semantic<'_>, call: &ast::CallExpr) -> bool {
    matches!(
        builtin(sema, call).as_deref(),
        Some("slice::raw::from_raw_parts" | "slice::raw::from_raw_parts_mut")
    )
}

fn explicit_slice(sema: &Semantic<'_>, cast: ast::CastExpr) -> Result<bool, Reason> {
    let mut input = ungroup(cast.expr().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    while let ast::Expr::BlockExpr(block) = input {
        input = ungroup(block.tail_expr().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    }
    let ast::Expr::CallExpr(call) = input else {
        return Ok(false);
    };
    Ok(slice_constructor(sema, &call) && raw_slice(&ty(sema, &cast.into())?))
}

fn implicit_slice(sema: &Semantic<'_>, call: ast::CallExpr) -> Result<bool, Reason> {
    if !slice_constructor(sema, &call) {
        return Ok(false);
    }
    implicit_raw_pointer(sema, ast::Expr::CallExpr(call), raw_slice)
}

fn implicit_raw_pointer<'db>(
    sema: &Semantic<'db>,
    mut expression: ast::Expr,
    accepts: impl Fn(&Type<'db>) -> bool,
) -> Result<bool, Reason> {
    let mut coerced = false;
    loop {
        if let Some(adjustments) = sema.expr_adjustments(&expression)
            && let [deref, borrow] = adjustments.as_slice()
            && matches!(deref.kind, Adjust::Deref(_))
            && matches!(borrow.kind, Adjust::Borrow(AutoBorrow::RawPtr(_)))
            && accepts(&borrow.target)
        {
            coerced = true;
        }
        // A tail expression can be coerced at its enclosing block. Stop at
        // the first substantive parent, and leave explicit casts to their site.
        let Some(parent) = expression
            .syntax()
            .ancestors()
            .skip(1)
            .find_map(ast::Expr::cast)
        else {
            return Ok(coerced);
        };
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "only transparent wrappers can carry this coercion"
        )]
        let child = match &parent {
            ast::Expr::BlockExpr(block) => block.tail_expr(),
            ast::Expr::ParenExpr(paren) => paren.expr(),
            ast::Expr::CastExpr(cast) if cast.expr().as_ref() == Some(&expression) => {
                return Ok(false);
            },
            _ => None,
        };
        if child.as_ref() != Some(&expression) {
            return Ok(coerced);
        }
        expression = parent;
    }
}

fn sole_argument(list: Option<ast::ArgList>) -> Result<ast::Expr, Reason> {
    let mut arguments = list.ok_or(Reason::NoNode)?.args();
    let first = arguments.next().ok_or(Reason::NoNode)?;
    if arguments.next().is_some() {
        return Err(Reason::NoNode);
    }
    Ok(first)
}

fn reference_size(sema: &Semantic<'_>, call: &ast::CallExpr) -> Result<bool, Reason> {
    if builtin(sema, call).as_deref() != Some("mem::size_of_val") {
        return Ok(false);
    }
    let argument = ty(sema, &sole_argument(call.arg_list())?)?;
    Ok(argument
        .as_reference()
        .is_some_and(|(inner, _)| inner.is_reference()))
}

/// The worker's type equality erases regions. Decline equality when a
/// reference or lifetime parameter could hide an actual conversion.
pub(crate) fn has_lifetime(
    db: &RootDatabase,
    ty: &Type<'_>,
    fuel: &mut u8,
) -> Result<bool, Reason> {
    *fuel = fuel.checked_sub(1).ok_or(Reason::UnknownType)?;
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    if ty.is_reference()
        || ty.as_adt().is_some_and(|adt| {
            !ra_ap_hir::GenericDef::Adt(adt)
                .lifetime_params(db)
                .is_empty()
        })
    {
        return Ok(true);
    }
    if let Some(inner) = ty.remove_raw_ptr().or_else(|| ty.as_slice()) {
        return has_lifetime(db, &inner, fuel);
    }
    if ty.is_array() {
        let (inner, _) = ty.as_array(db).ok_or(Reason::UnknownType)?;
        return has_lifetime(db, &inner, fuel);
    }
    if ty.is_tuple() {
        for element in ty.tuple_fields(db) {
            if has_lifetime(db, &element, fuel)? {
                return Ok(true);
            }
        }
    } else {
        for parameter in ty.type_arguments() {
            if has_lifetime(db, &parameter, fuel)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn transmute(
    sema: &Semantic<'_>,
    call: &ast::CallExpr,
    check: PointerCheck,
) -> Result<bool, Reason> {
    if builtin(sema, call).as_deref() != Some("intrinsics::transmute") {
        return Ok(false);
    }
    let argument = sole_argument(call.arg_list())?;
    let generic_arguments = path(call).and_then(|path| {
        path.segment()
            .and_then(|segment| segment.generic_arg_list())
    });
    let input = sema
        .type_of_expr(&argument)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    let output = ty(sema, &call.clone().into())?;
    if input.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let pointee = input.remove_raw_ptr().is_some_and(|inner| inner == output)
        || (!input.is_int_or_uint() && output.remove_raw_ptr().is_some_and(|inner| inner == input));
    let integer = input.is_int_or_uint();
    let output_bool = output
        .as_builtin()
        .is_some_and(|builtin| builtin.name().as_str() == "bool");
    let non_zero = output.as_adt().is_some_and(|adt| {
        crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
            == Some("num::nonzero::NonZero")
            && output.type_arguments().next().as_ref() == Some(&input)
    });
    let same = input == output && !input.is_unknown();
    let standard_collection = |ty: &Type<'_>| {
        ty.as_adt().is_some_and(|adt| {
            matches!(
                crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref(),
                Some(
                    "vec::Vec"
                        | "collections::vec_deque::VecDeque"
                        | "collections::binary_heap::BinaryHeap"
                        | "collections::hash::map::HashMap"
                        | "collections::hash::set::HashSet"
                        | "collections::btree::map::BTreeMap"
                        | "collections::btree::set::BTreeSet"
                )
            )
        })
    };
    let collection_layout_differs = if standard_collection(&input)
        && standard_collection(&output)
        && input.as_adt() == output.as_adt()
    {
        let mut differs = false;
        for (from, to) in input.type_arguments().zip(output.type_arguments()) {
            let from_layout = from
                .layout(sema.db)
                .map_err(|_layout| Reason::UnknownLayout)?;
            let to_layout = to
                .layout(sema.db)
                .map_err(|_layout| Reason::UnknownLayout)?;
            differs |=
                from_layout.size() != to_layout.size() || from_layout.align() != to_layout.align();
        }
        differs
    } else {
        false
    };
    let annotated = generic_arguments.is_some_and(|args| {
        args.generic_args().count() >= 2
            && !args.generic_args().any(|argument| {
                matches!(
                    argument,
                    ast::GenericArg::TypeArg(argument)
                        if argument.ty().is_some_and(|ty| matches!(ty, ast::Type::InferType(_)))
                )
            })
    });
    let result = match check {
        PointerCheck::PointeeTransmute => pointee,
        PointerCheck::WrongTransmute => {
            input
                .as_builtin()
                .is_some_and(|builtin| matches!(builtin.name().as_str(), "char" | "f32" | "f64"))
                && (output.is_raw_ptr() || output.as_reference().is_some())
        },
        PointerCheck::UselessTransmute => {
            if same {
                !has_lifetime(sema.db, &input, &mut 64)?
            } else if let Some((referent, _)) = input.as_reference()
                && output.is_raw_ptr()
            {
                !has_lifetime(sema.db, &referent, &mut 64)?
            } else {
                false
            }
        },
        PointerCheck::MissingTransmuteAnnotations => !annotated,
        PointerCheck::TransmuteIntToNonZero => integer && non_zero,
        PointerCheck::TransmuteIntToBool => {
            integer
                && output_bool
                && input
                    .as_builtin()
                    .is_some_and(|builtin| matches!(builtin.name().as_str(), "i8" | "u8"))
        },
        PointerCheck::UnsoundCollectionTransmute => collection_layout_differs,
        PointerCheck::EagerTransmute => {
            crate::eager_transmute::check(sema, call, &argument, &input, &output)?
        },
        PointerCheck::NullComparison
        | PointerCheck::PointerEquality
        | PointerCheck::AnyPointerOperand
        | PointerCheck::AsmMacroInput
        | PointerCheck::OffsetCast
        | PointerCheck::PointerOffsetLiteral
        | PointerCheck::ZeroSizedOffset
        | PointerCheck::RawSliceCast
        | PointerCheck::ReferenceSize
        | PointerCheck::ByteCount
        | PointerCheck::SliceElementSizeTransmute
        | PointerCheck::NullReferenceTransmute
        | PointerCheck::NullFunctionTransmute
        | PointerCheck::RawPointerPairTransmute
        | PointerCheck::ReferencePairTransmute
        | PointerCheck::PointerReferenceTransmute
        | PointerCheck::BytesStringTransmute
        | PointerCheck::PointerCastTransmute
        | PointerCheck::RedundantCast
        | PointerCheck::RawPointerOperand
        | PointerCheck::MutableReferenceOperand
        | PointerCheck::FunctionItemOperand
        | PointerCheck::WrittenReferenceCast
        | PointerCheck::ImplicitRawBorrow
        | PointerCheck::SameMutabilityCast
        | PointerCheck::PointerConstnessCast
        | PointerCheck::NullPointerConstnessCast
        | PointerCheck::StandardAsPtrCastMut
        | PointerCheck::PointerDerivedSwap => false,
    };
    Ok(result)
}

fn standard_as_ptr_cast_mut(sema: &Semantic<'_>, cast: &ast::CastExpr) -> Result<bool, Reason> {
    let Some(ast::Expr::MethodCallExpr(call)) = cast.expr().and_then(crate::pointers::ungroup)
    else {
        return Ok(false);
    };
    if call.name_ref().is_none_or(|name| name.text() != "as_ptr")
        || call
            .arg_list()
            .is_none_or(|arguments| arguments.args().next().is_some())
    {
        return Ok(false);
    }
    let method = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let Some(item) = method.as_assoc_item(sema.db) else {
        return Ok(false);
    };
    let AssocItemContainer::Impl(implementation) = item.container(sema.db) else {
        return Ok(false);
    };
    if implementation.trait_(sema.db).is_some()
        || !method.module(sema.db).krate(sema.db).is_builtin(sema.db)
        || method.name(sema.db).as_str() != "as_ptr"
    {
        return Ok(false);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let receiver_type = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    let standard_receiver = receiver_type.is_slice()
        || crate::collection_use::standard(sema, &receiver_type, &["string::String", "vec::Vec"]);
    if !standard_receiver {
        return Ok(false);
    }
    let input = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(call))
        .ok_or(Reason::UnknownType)?
        .original;
    let output = sema
        .type_of_expr(&ast::Expr::CastExpr(cast.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    Ok(matches!(
        (input.as_raw_ptr(), output.as_raw_ptr()),
        (Some((_, Mutability::Shared)), Some((_, Mutability::Mut)))
    ))
}

fn pointer_constness_cast(sema: &Semantic<'_>, cast: &ast::CastExpr) -> Result<bool, Reason> {
    let operand = cast.expr().ok_or(Reason::NoNode)?;
    if let Some(ast::Type::PtrType(target)) = cast.ty()
        && matches!(target.ty(), Some(ast::Type::InferType(_)))
        && let ast::Expr::MacroExpr(expression) = &operand
    {
        let call = expression.macro_call().ok_or(Reason::NoNode)?;
        let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
        if !item.module(sema.db).krate(sema.db).is_builtin(sema.db)
            || !matches!(item.name(sema.db).as_str(), "addr_of" | "addr_of_mut")
        {
            return Ok(false);
        }
    }
    // A cast target can give an unresolved operand an inferred type.
    if let ast::Expr::PathExpr(path) = &operand
        && sema
            .resolve_path(&path.path().ok_or(Reason::NoNode)?)
            .is_none()
    {
        return Err(Reason::UnknownType);
    }
    let input = sema
        .type_of_expr(&operand)
        .ok_or(Reason::UnknownType)?
        .original;
    let output = sema
        .type_of_expr(&ast::Expr::CastExpr(cast.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    if input.contains_unknown() || output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some((from_pointee, from_mutability)) = input.as_raw_ptr() else {
        return Ok(false);
    };
    let Some((to_pointee, to_mutability)) = output.as_raw_ptr() else {
        return Ok(false);
    };
    if from_mutability == to_mutability || from_pointee != to_pointee {
        return Ok(false);
    }
    if crate::pointers::has_lifetime(sema.db, &from_pointee, &mut 64)?
        || crate::pointers::has_lifetime(sema.db, &to_pointee, &mut 64)?
    {
        return Ok(false);
    }
    Ok(true)
}

#[derive(Clone, Copy)]
enum Position {
    Numerator,
    Denominator,
}

impl Position {
    fn flip(self) -> Self {
        match self {
            Self::Numerator => Self::Denominator,
            Self::Denominator => Self::Numerator,
        }
    }
}

fn size_type<'db>(sema: &Semantic<'db>, call: &ast::CallExpr) -> Option<Type<'db>> {
    match builtin(sema, call)?.as_str() {
        "mem::size_of" => {
            let segment = path(call)?.segment()?;
            let ast::GenericArg::TypeArg(arg) =
                segment.generic_arg_list()?.generic_args().next()?
            else {
                return None;
            };
            sema.resolve_type(&arg.ty()?)
        },
        "mem::size_of_val" => {
            let argument = call.arg_list()?.args().next()?;
            let info = sema.type_of_expr(&argument)?;
            info.adjusted().as_reference().map(|(inner, _)| inner)
        },
        _ => None,
    }
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "only calls, products, quotients and casts carry size factors"
)]
fn size_factor<'db>(
    sema: &Semantic<'db>,
    expression: ast::Expr,
    position: Position,
    remaining: &mut u16,
) -> Result<Option<Type<'db>>, Reason> {
    *remaining = remaining.checked_sub(1).ok_or(Reason::UnknownType)?;
    match ungroup(expression).ok_or(Reason::NoNode)? {
        ast::Expr::CallExpr(call) if matches!(position, Position::Numerator) => {
            Ok(size_type(sema, &call))
        },
        ast::Expr::BinExpr(binary) => {
            let right_position = match binary.op_kind() {
                Some(ast::BinaryOp::ArithOp(ast::ArithOp::Mul)) => position,
                Some(ast::BinaryOp::ArithOp(ast::ArithOp::Div)) => position.flip(),
                _ => return Ok(None),
            };
            if let Some(found) = size_factor(
                sema,
                binary.lhs().ok_or(Reason::NoNode)?,
                position,
                remaining,
            )? {
                return Ok(Some(found));
            }
            size_factor(
                sema,
                binary.rhs().ok_or(Reason::NoNode)?,
                right_position,
                remaining,
            )
        },
        ast::Expr::CastExpr(cast) => size_factor(
            sema,
            cast.expr().ok_or(Reason::NoNode)?,
            position,
            remaining,
        ),
        _ => Ok(None),
    }
}

fn byte_count(sema: &Semantic<'_>, expression: ast::Expr) -> Result<bool, Reason> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "element counts here belong only to call arguments"
    )]
    let (pointee, count) = match expression {
        ast::Expr::CallExpr(call) => {
            let count_index_after_pointer = match builtin(sema, &call).as_deref() {
                Some("ptr::copy" | "ptr::copy_nonoverlapping" | "ptr::swap_nonoverlapping") => 1,
                Some(
                    "ptr::slice_from_raw_parts"
                    | "ptr::slice_from_raw_parts_mut"
                    | "slice::raw::from_raw_parts"
                    | "slice::raw::from_raw_parts_mut",
                ) => 0,
                _ => return Ok(false),
            };
            let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
            let first = args.next().ok_or(Reason::NoNode)?;
            let pointer = sema
                .type_of_expr(&first)
                .ok_or(Reason::UnknownType)?
                .adjusted();
            (
                pointer.remove_raw_ptr(),
                args.nth(count_index_after_pointer).ok_or(Reason::NoNode)?,
            )
        },
        ast::Expr::MethodCallExpr(call) if builtin_method(sema, &call) => {
            let receiver = ty(sema, &call.receiver().ok_or(Reason::NoNode)?)?;
            let count = call
                .arg_list()
                .and_then(|list| list.args().last())
                .ok_or(Reason::NoNode)?;
            (receiver.remove_raw_ptr(), count)
        },
        _ => return Ok(false),
    };
    let Some(pointee) = pointee else {
        return Ok(false);
    };
    if pointee.contains_unknown() || integer(&pointee, "u8") {
        return Ok(false);
    }
    Ok(size_factor(sema, count, Position::Numerator, &mut 256)?
        .is_some_and(|sized| !sized.contains_unknown() && sized == pointee))
}

fn null_pointer_constructor<'db>(
    sema: &Semantic<'db>,
    expression: ast::Expr,
) -> Result<Option<(String, Type<'db>)>, Reason> {
    let Some(ast::Expr::CallExpr(call)) = crate::pointers::ungroup(expression) else {
        return Ok(None);
    };
    let Some(path) = builtin(sema, &call) else {
        return Ok(None);
    };
    if !matches!(path.as_str(), "ptr::null" | "ptr::null_mut") {
        return Ok(None);
    }
    let pointer = ty(sema, &ast::Expr::CallExpr(call))?;
    Ok(Some((path, pointer)))
}

fn null_pointer_constness_cast(sema: &Semantic<'_>, cast: &ast::CastExpr) -> Result<bool, Reason> {
    let Some((constructor, input)) =
        null_pointer_constructor(sema, cast.expr().ok_or(Reason::NoNode)?)?
    else {
        return Ok(false);
    };
    let output = ty(sema, &ast::Expr::CastExpr(cast.clone()))?;
    let (Some((input_pointee, input_mutability)), Some((output_pointee, output_mutability))) =
        (input.as_raw_ptr(), output.as_raw_ptr())
    else {
        return Ok(false);
    };
    let expected = if constructor == "ptr::null" {
        Mutability::Shared
    } else {
        Mutability::Mut
    };
    Ok(input_mutability == expected
        && input_pointee == output_pointee
        && input_mutability != output_mutability)
}

fn null_pointer_constness_method(
    sema: &Semantic<'_>,
    call: &ast::MethodCallExpr,
) -> Result<bool, Reason> {
    let name = call.name_ref().ok_or(Reason::NoNode)?;
    let method_name = name.text();
    let expected = match method_name {
        "cast_mut" => ("ptr::null", Mutability::Shared),
        "cast_const" => ("ptr::null_mut", Mutability::Mut),
        _ => return Ok(false),
    };
    let Some((constructor, input)) =
        null_pointer_constructor(sema, call.receiver().ok_or(Reason::NoNode)?)?
    else {
        return Ok(false);
    };
    if constructor != expected.0 {
        return Ok(false);
    }
    let method = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    if !method.module(sema.db).krate(sema.db).is_builtin(sema.db) {
        return Ok(false);
    }
    let output = ty(sema, &ast::Expr::MethodCallExpr(call.clone()))?;
    let (Some((input_pointee, input_mutability)), Some((output_pointee, output_mutability))) =
        (input.as_raw_ptr(), output.as_raw_ptr())
    else {
        return Ok(false);
    };
    Ok(input_mutability == expected.1
        && input_pointee == output_pointee
        && input_mutability != output_mutability)
}

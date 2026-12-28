//! Resolve directly written pointer operations against standard item identities.
use ra_ap_hir::{Adjust, AutoBorrow, ModuleDef, PathResolution, Semantics, Type};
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
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let holds = match (check, expression) {
        (PointerCheck::NullComparison, ast::Expr::BinExpr(binary)) => {
            is_null(sema, binary.lhs().ok_or(Reason::NoNode)?)
                != is_null(sema, binary.rhs().ok_or(Reason::NoNode)?)
        },
        (PointerCheck::PointerEquality, ast::Expr::BinExpr(binary)) => {
            pointer_equality(sema, &binary)?
        },
        (PointerCheck::OffsetCast, ast::Expr::MethodCallExpr(call)) => offset_cast(sema, &call)?,
        (PointerCheck::ZeroSizedOffset, ast::Expr::MethodCallExpr(call)) => {
            zero_sized(sema, &call)?
        },
        (PointerCheck::RawSliceCast, ast::Expr::CastExpr(cast)) => explicit_slice(sema, cast)?,
        (PointerCheck::RawSliceCast, ast::Expr::CallExpr(call)) => implicit_slice(sema, call)?,
        (PointerCheck::ReferenceSize, ast::Expr::CallExpr(call)) => reference_size(sema, &call)?,
        (PointerCheck::ByteCount, expression) => byte_count(sema, expression)?,
        (PointerCheck::PointeeTransmute, ast::Expr::CallExpr(call)) => transmute(sema, call)?,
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
            transmute_types(sema, &call, |input, output| {
                input.is_raw_ptr() && output.as_reference().is_some()
            })?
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

fn standard_transmute<'db>(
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

fn null_expression(sema: &Semantic<'_>, expression: &ast::Expr) -> bool {
    match ungroup(expression.clone()) {
        Some(ast::Expr::Literal(literal)) => {
            let value = literal.token().text().replace('_', "");
            [
                "0", "0u8", "0u16", "0u32", "0u64", "0u128", "0usize", "0i8", "0i16", "0i32",
                "0i64", "0i128", "0isize", "0x0", "0b0", "0o0",
            ]
            .contains(&value.as_str())
        },
        Some(ast::Expr::CastExpr(cast)) => cast
            .expr()
            .is_some_and(|inner| null_expression(sema, &inner)),
        Some(ast::Expr::CallExpr(call)) => match builtin(sema, &call).as_deref() {
            Some("ptr::null" | "ptr::null_mut") => true,
            Some("ptr::without_provenance" | "ptr::without_provenance_mut") => call
                .arg_list()
                .and_then(|list| list.args().next())
                .is_some_and(|value| null_expression(sema, &value)),
            _ => false,
        },
        Some(ast::Expr::BlockExpr(block)) => block
            .tail_expr()
            .is_some_and(|inner| null_expression(sema, &inner)),
        _ => false,
    }
}

fn null_transmute(
    sema: &Semantic<'_>,
    call: &ast::CallExpr,
    function: bool,
) -> Result<bool, Reason> {
    let Some((argument, output)) = standard_transmute(sema, call)? else {
        return Ok(false);
    };
    Ok(null_expression(sema, &argument)
        && if function {
            output.is_fn()
        } else {
            output.as_reference().is_some()
        })
}

fn slice_element_size(sema: &Semantic<'_>, cast: ast::CastExpr) -> Result<bool, Reason> {
    let input_expr = ungroup(cast.expr().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let input = sema
        .type_of_expr(&input_expr)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    let output = ty(sema, &ast::Expr::CastExpr(cast))?;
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
    let Some((element, from_mutability)) = input.as_reference() else {
        return Ok(false);
    };
    let Some((target, to_mutability)) = output.as_reference() else {
        return Ok(false);
    };
    Ok(element.as_slice().is_some_and(|item| {
        item.as_builtin()
            .is_some_and(|builtin| builtin.name().as_str() == "u8")
    }) && target.is_str()
        && from_mutability == to_mutability)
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
        let Some(ast::Expr::PrefixExpr(borrow)) = ungroup((*argument).clone()) else {
            return false;
        };
        if borrow.op_token().is_none_or(|token| token.text() != "&")
            || !borrow.syntax().text().to_string().starts_with("&mut")
        {
            return false;
        }
        let Some(ast::Expr::PrefixExpr(deref)) = borrow.expr().and_then(ungroup) else {
            return false;
        };
        deref.op_token().is_some_and(|token| token.text() == "*")
            && deref
                .expr()
                .and_then(|value| sema.type_of_expr(&value))
                .is_some_and(|info| info.original.is_raw_ptr())
    }))
}

fn ungroup(mut expression: ast::Expr) -> Option<ast::Expr> {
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
    let mut expression = ast::Expr::CallExpr(call);
    let mut coerced = false;
    loop {
        if let Some(adjustments) = sema.expr_adjustments(&expression)
            && let [deref, borrow] = adjustments.as_slice()
            && matches!(deref.kind, Adjust::Deref(_))
            && matches!(borrow.kind, Adjust::Borrow(AutoBorrow::RawPtr(_)))
            && raw_slice(&borrow.target)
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

fn transmute(sema: &Semantic<'_>, call: ast::CallExpr) -> Result<bool, Reason> {
    if builtin(sema, &call).as_deref() != Some("intrinsics::transmute") {
        return Ok(false);
    }
    let argument = sole_argument(call.arg_list())?;
    let input = sema
        .type_of_expr(&argument)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    let output = ty(sema, &call.into())?;
    if input.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    // Clippy leaves primitive integer-to-pointer conversions to the compiler lint.
    Ok(input.remove_raw_ptr().is_some_and(|inner| inner == output)
        || (!input.is_int_or_uint() && output.remove_raw_ptr().is_some_and(|inner| inner == input)))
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

//! Whether an expression is a compile-time integer, as Clippy's evaluator sees it.
use ra_ap_hir::{Semantics, PathResolution, ModuleDef};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode,
    ast::{self, Expr, BinaryOp, ArithOp, UnaryOp, LiteralKind},
};
use whippy_evidence::{Constant, Reason};

/// Operators can follow one immutable local. Method arguments and local
/// initializers evaluate constants without following another local.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    Operand,
    WithoutLocals,
}

fn operation(expr: &ast::BinExpr) -> Option<ArithOp> {
    match expr.op_kind()? {
        BinaryOp::ArithOp(op) => Some(op),
        BinaryOp::Assignment { op } => op,
        BinaryOp::LogicOp(_) | BinaryOp::CmpOp(_) => None,
    }
}

// Rust truncates a left shift to the operand's width before evaluating
// enclosing expressions. A signed right shift must preserve its sign.
fn shift<T: TryFrom<i128> + TryInto<i128>>(
    value: i128,
    count: i128,
    checked: fn(T, u32) -> Option<T>,
) -> Constant {
    let (Ok(value), Ok(count)) = (T::try_from(value), u32::try_from(count)) else {
        return Constant::Unknown;
    };
    let Some(result) = checked(value, count) else {
        return Constant::Unknown;
    };
    match result.try_into() {
        Ok(integer) => Constant::Integer(integer),
        Err(_outside_signed_range) => Constant::Unknown,
    }
}

#[derive(Clone, Copy)]
enum IntegerBytes {
    Signed(u64),
    Unsigned(u64),
}

fn shift_type(
    sema: &Semantics<'_, RootDatabase>,
    lhs: &Expr,
) -> Result<Option<IntegerBytes>, Reason> {
    let ty = sema.type_of_expr(lhs).ok_or(Reason::UnknownType)?.original;
    let Some(primitive) = ty.as_builtin() else {
        return Ok(None);
    };
    // Ask for the target layout, including for inferred array indices.
    let bytes = ty
        .layout(sema.db)
        .map_err(|_error| Reason::UnknownLayout)?
        .size();
    if primitive.is_int() {
        Ok(Some(IntegerBytes::Signed(bytes)))
    } else if primitive.is_uint() {
        Ok(Some(IntegerBytes::Unsigned(bytes)))
    } else {
        Ok(None)
    }
}

fn evaluate(op: ArithOp, a: i128, b: i128, operand: Option<IntegerBytes>) -> Constant {
    use IntegerBytes::{Signed, Unsigned};
    macro_rules! fixed_width {
        ($checked:ident) => {
            match operand {
                Some(Signed(1)) => shift(a, b, i8::$checked),
                Some(Signed(2)) => shift(a, b, i16::$checked),
                Some(Signed(4)) => shift(a, b, i32::$checked),
                Some(Signed(8)) => shift(a, b, i64::$checked),
                Some(Signed(16)) => shift(a, b, i128::$checked),
                Some(Unsigned(1)) => shift(a, b, u8::$checked),
                Some(Unsigned(2)) => shift(a, b, u16::$checked),
                Some(Unsigned(4)) => shift(a, b, u32::$checked),
                Some(Unsigned(8)) => shift(a, b, u64::$checked),
                Some(Unsigned(16)) => shift(a, b, u128::$checked),
                Some(Signed(_) | Unsigned(_)) | None => Constant::Unknown,
            }
        };
    }
    match op {
        ArithOp::Add => a.checked_add(b),
        ArithOp::Sub => a.checked_sub(b),
        ArithOp::Mul => a.checked_mul(b),
        ArithOp::Div => a.checked_div(b),
        ArithOp::Rem => a.checked_rem(b),
        ArithOp::Shl => return fixed_width!(checked_shl),
        ArithOp::Shr => return fixed_width!(checked_shr),
        ArithOp::BitXor => Some(a ^ b),
        ArithOp::BitOr => Some(a | b),
        ArithOp::BitAnd => Some(a & b),
    }
    .map_or(Constant::Unknown, Constant::Integer)
}

/// The initializer of a plain `let name = init;` binding. Parameters, mutable,
/// destructured, deferred and pattern bindings have none.
pub(crate) fn initializer(
    sema: &Semantics<'_, RootDatabase>,
    local: ra_ap_hir::Local<'_>,
) -> Option<Expr> {
    let source = local.primary_source(sema.db);
    let binding = source.as_ident_pat()?;
    if binding.mut_token().is_some() || binding.ref_token().is_some() || binding.pat().is_some() {
        return None;
    }
    // Register the tree so that names inside the initializer resolve.
    sema.parse_or_expand(source.source.file_id);
    let statement = ast::LetStmt::cast(binding.syntax().parent()?)?;
    if statement.let_else().is_some() {
        return None;
    }
    statement.initializer()
}

pub fn of(sema: &Semantics<'_, RootDatabase>, expr: &Expr) -> Result<Constant, Reason> {
    // Only the complete length expression inherits the array's evaluated size.
    if let Expr::CallExpr(call) = expr
        && matches!(call.expr(), Some(Expr::PathExpr(_)))
        && let Some(arg) = expr
            .syntax()
            .ancestors()
            .skip(1)
            .skip_while(|node| ast::ParenExpr::can_cast(node.kind()))
            .next()
            .and_then(ast::ConstArg::cast)
        && let Some(array) = arg.syntax().parent().and_then(ast::ArrayType::cast)
    {
        let parent = array.syntax().parent().ok_or(Reason::NoNode)?;
        let field = if let Some(record) = ast::RecordField::cast(parent.clone()) {
            sema.to_def(&record)
        } else {
            let tuple = ast::TupleField::cast(parent).ok_or(Reason::NoNode)?;
            sema.to_def(&tuple)
        }
        .ok_or(Reason::Unresolved)?;
        let (_, length) = field
            .ty(sema.db)
            .as_array(sema.db)
            .ok_or(Reason::UnknownConstValue)?;
        return i128::try_from(length)
            .map(Constant::Integer)
            .map_err(|_| Reason::UnknownConstValue);
    }
    value(sema, expr, 16, Reading::Operand)
}

/// Whether a written push value is a literal, immutable literal local or named integer constant.
pub fn repeated_push_value(
    sema: &Semantics<'_, RootDatabase>,
    expr: &Expr,
) -> Result<bool, Reason> {
    match expr {
        Expr::Literal(_) => Ok(true),
        Expr::PathExpr(path) => match sema
            .resolve_path(&path.path().ok_or(Reason::NoNode)?)
            .ok_or(Reason::Unresolved)?
        {
            PathResolution::Local(local) => {
                let Some(initializer) = initializer(sema, local) else {
                    return Ok(false);
                };
                match initializer {
                    Expr::Literal(_) => Ok(true),
                    Expr::PathExpr(path) => {
                        let resolution = sema
                            .resolve_path(&path.path().ok_or(Reason::NoNode)?)
                            .ok_or(Reason::Unresolved)?;
                        Ok(
                            matches!(resolution, PathResolution::Def(ModuleDef::Const(_)))
                                && integer_expression(sema, expr)?,
                        )
                    },
                    _ => Ok(false),
                }
            },
            PathResolution::Def(ModuleDef::Const(_)) => integer_expression(sema, expr),
            _ => Ok(false),
        },
        _ => Ok(false),
    }
}

fn integer_expression(sema: &Semantics<'_, RootDatabase>, expr: &Expr) -> Result<bool, Reason> {
    let ty = sema.type_of_expr(expr).ok_or(Reason::UnknownType)?.original;
    Ok(ty
        .as_builtin()
        .is_some_and(|primitive| primitive.is_int() || primitive.is_uint()))
}

/// Evaluate closed integer syntax and check the Rust width at every operation.
pub(crate) fn closed_integer(
    sema: &Semantics<'_, RootDatabase>,
    expr: &Expr,
    depth: u8,
) -> Result<Option<i128>, Reason> {
    let Some(next) = depth.checked_sub(1) else {
        return Ok(None);
    };
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Other expressions have no supported constant value"
    )]
    let number = match expr {
        Expr::Literal(literal) => match literal.kind() {
            LiteralKind::IntNumber(number) => number
                .value()
                .map_err(|_invalid| Reason::InvalidLiteral)
                .map(|value| i128::try_from(value).ok())?,
            LiteralKind::String(_)
            | LiteralKind::ByteString(_)
            | LiteralKind::CString(_)
            | LiteralKind::FloatNumber(_)
            | LiteralKind::Char(_)
            | LiteralKind::Byte(_)
            | LiteralKind::Bool(_) => None,
        },
        Expr::ParenExpr(paren) => {
            return closed_integer(sema, &paren.expr().ok_or(Reason::NoNode)?, next);
        },
        Expr::CastExpr(cast) => closed_integer(sema, &cast.expr().ok_or(Reason::NoNode)?, next)?,
        Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(UnaryOp::Neg) => {
            closed_integer(sema, &prefix.expr().ok_or(Reason::NoNode)?, next)?
                .and_then(i128::checked_neg)
        },
        Expr::BinExpr(binary) => {
            let Some(BinaryOp::ArithOp(op)) = binary.op_kind() else {
                return Ok(None);
            };
            let left = binary.lhs().ok_or(Reason::NoNode)?;
            let right = binary.rhs().ok_or(Reason::NoNode)?;
            let (Some(left_value), Some(right_value)) = (
                closed_integer(sema, &left, next)?,
                closed_integer(sema, &right, next)?,
            ) else {
                return Ok(None);
            };
            let shift = if matches!(op, ArithOp::Shl | ArithOp::Shr) {
                shift_type(sema, &left)?
            } else {
                None
            };
            match evaluate(op, left_value, right_value, shift) {
                Constant::Integer(value) => Some(value),
                Constant::Unknown | Constant::Runtime => None,
            }
        },
        _ => None,
    };
    let Some(number) = number else {
        return Ok(None);
    };
    let Some(width) = shift_type(sema, expr)? else {
        return Ok(None);
    };
    Ok(fits(number, width).then_some(number))
}

fn fits(number: i128, width: IntegerBytes) -> bool {
    match width {
        IntegerBytes::Signed(1) => i8::try_from(number).is_ok(),
        IntegerBytes::Signed(2) => i16::try_from(number).is_ok(),
        IntegerBytes::Signed(4) => i32::try_from(number).is_ok(),
        IntegerBytes::Signed(8) => i64::try_from(number).is_ok(),
        IntegerBytes::Signed(16) => true,
        IntegerBytes::Unsigned(1) => u8::try_from(number).is_ok(),
        IntegerBytes::Unsigned(2) => u16::try_from(number).is_ok(),
        IntegerBytes::Unsigned(4) => u32::try_from(number).is_ok(),
        IntegerBytes::Unsigned(8) => u64::try_from(number).is_ok(),
        IntegerBytes::Unsigned(16) => number >= 0,
        IntegerBytes::Signed(_) | IntegerBytes::Unsigned(_) => false,
    }
}

pub fn direct(sema: &Semantics<'_, RootDatabase>, expr: &Expr) -> Result<Constant, Reason> {
    // A whole discriminant can contain casts and associated constants. Let
    // rust-analyzer evaluate it in the enum's target representation.
    if let Some(argument) = expr.syntax().parent().and_then(ast::ConstArg::cast)
        && let Some(variant) = argument.syntax().parent().and_then(ast::Variant::cast)
    {
        if argument
            .syntax()
            .descendants()
            .any(|node| ast::MacroCall::can_cast(node.kind()))
        {
            return Err(Reason::UnknownDiscriminant);
        }
        return sema
            .to_def(&variant)
            .ok_or(Reason::Unresolved)?
            .eval(sema.db)
            .map(Constant::Integer)
            .map_err(|_error| Reason::UnknownDiscriminant);
    }
    if let Expr::PrefixExpr(prefix) = expr
        && prefix.op_kind() == Some(UnaryOp::Deref)
        && let Some(inner) = prefix.expr()
        && matches!(
            inner,
            Expr::CallExpr(_) | Expr::MethodCallExpr(_) | Expr::RefExpr(_)
        )
    {
        return value(sema, &inner, 16, Reading::WithoutLocals);
    }
    value(sema, expr, 16, Reading::WithoutLocals)
}

fn value(
    sema: &Semantics<'_, RootDatabase>,
    expr: &Expr,
    depth: u8,
    reading: Reading,
) -> Result<Constant, Reason> {
    use Constant::{Unknown, Integer, Runtime};
    let Some(next) = depth.checked_sub(1) else {
        return Ok(Unknown);
    };
    if let Expr::RefExpr(reference) = expr
        && let Some(inner) = reference.expr()
    {
        return value(sema, &inner, next, reading);
    }
    if let Expr::ParenExpr(paren) = expr
        && let Some(inner) = paren.expr()
    {
        return value(sema, &inner, next, reading);
    }
    if let Expr::Literal(literal) = expr
        && let LiteralKind::IntNumber(number) = literal.kind()
    {
        let raw = number
            .value()
            .map_err(|_invalid_integer| Reason::InvalidLiteral)?;
        return Ok(match i128::try_from(raw) {
            Ok(n) => Integer(n),
            Err(_outside_signed_range) => Unknown,
        });
    }
    if let Expr::PathExpr(path) = expr
        && let Some(path) = path.path()
    {
        match sema.resolve_path(&path) {
            Some(PathResolution::Local(local)) => {
                if reading == Reading::WithoutLocals {
                    return Ok(Runtime);
                }
                return match initializer(sema, local) {
                    Some(init) => value(sema, &init, next, Reading::WithoutLocals),
                    None => Ok(Runtime),
                };
            },
            Some(PathResolution::Def(ModuleDef::Const(item))) => {
                if let Some(source) = sema.source(item)
                    && let Some(body) = source.value.body()
                {
                    return value(sema, &body, next, Reading::Operand);
                }
            },
            Some(_) | None => {},
        }
    }
    // Calls in initializers and direct method arguments require runtime evaluation.
    if reading == Reading::WithoutLocals
        && matches!(expr, Expr::CallExpr(_) | Expr::MethodCallExpr(_))
    {
        return Ok(Runtime);
    }
    if let Expr::PrefixExpr(prefix) = expr
        && prefix.op_kind() == Some(UnaryOp::Neg)
        && let Some(inner) = prefix.expr()
        && let Integer(n) = value(sema, &inner, next, reading)?
    {
        return Ok(n.checked_neg().map_or(Unknown, Integer));
    }
    if let Expr::BinExpr(bin) = expr
        && let (Some(op), Some(lhs), Some(rhs)) = (operation(bin), bin.lhs(), bin.rhs())
    {
        match (
            value(sema, &lhs, next, reading)?,
            value(sema, &rhs, next, reading)?,
        ) {
            (Integer(a), Integer(b)) => {
                let operand = if matches!(op, ArithOp::Shl | ArithOp::Shr) {
                    shift_type(sema, &lhs)?
                } else {
                    None
                };
                return Ok(evaluate(op, a, b, operand));
            },
            (Runtime, Integer(_) | Runtime) | (Integer(_), Runtime)
                if matches!(
                    op,
                    ArithOp::Add | ArithOp::Sub | ArithOp::Mul | ArithOp::Div | ArithOp::Rem
                ) =>
            {
                return Ok(Runtime);
            },
            (Runtime, _) | (_, Runtime) if reading == Reading::WithoutLocals => return Ok(Runtime),
            _ => {},
        }
    }
    Ok(Unknown)
}

#[cfg(test)]
#[path = "tests/constant.rs"]
mod tests;

/// A pattern endpoint names a constant in the value namespace, or it
/// introduces a local that cannot be an integer endpoint.
pub fn pattern(
    sema: &Semantics<'_, RootDatabase>,
    source: &ast::SourceFile,
    span: whippy_evidence::Span,
) -> Result<Constant, Reason> {
    let pattern = crate::answer::node::<ast::Pat>(source, span).ok_or(Reason::NoNode)?;
    if matches!(pattern, ast::Pat::LiteralPat(_)) {
        // Only malformed or overflowing literals reach this path.
        return Err(Reason::InvalidLiteral);
    }
    let item = if let ast::Pat::PathPat(path) = pattern {
        let path = path.path().ok_or(Reason::NoNode)?;
        let Some(PathResolution::Def(item)) = sema.resolve_path(&path) else {
            return Err(Reason::Unresolved);
        };
        item
    } else if let ast::Pat::IdentPat(binding) = pattern {
        if sema.to_def(&binding).is_some() {
            return Ok(Constant::Runtime);
        }
        sema.resolve_bind_pat_to_const(&binding)
            .ok_or(Reason::Unresolved)?
    } else {
        return Err(Reason::NoNode);
    };
    let ModuleDef::Const(item) = item else {
        return Err(Reason::UnknownPatternValue);
    };
    let expression = sema
        .source(item)
        .and_then(|source| source.value.body())
        .ok_or(Reason::Unresolved)?;
    if !matches!(expression, Expr::Literal(_) | Expr::PrefixExpr(_)) {
        return Err(Reason::UnknownPatternValue);
    }
    match direct(sema, &expression)? {
        integer @ Constant::Integer(_) => Ok(integer),
        Constant::Unknown | Constant::Runtime => Err(Reason::UnknownPatternValue),
    }
}

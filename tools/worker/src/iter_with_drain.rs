//! Resolve full drain calls on owned standard vectors.
use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{SourceFile, ast, ast::RangeItem, ast::HasArgList};
use whippy_evidence::{Answer, DrainSequence, Reason, Span};

pub fn of(
    sema: &crate::extraction::Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if call.name_ref().is_none_or(|name| name.text() != "drain") {
        return Ok(Answer::FullDrain(None));
    }
    let method = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    if !method.module(sema.db).krate(sema.db).is_builtin(sema.db) {
        return Ok(Answer::FullDrain(None));
    }
    let Some(receiver) = call.receiver() else {
        return Err(Reason::NoNode);
    };
    let receiver_type = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    let Some(adt) = receiver_type.as_adt() else {
        return Ok(Answer::FullDrain(None));
    };
    let Some(actual_path) = crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)) else {
        return Ok(Answer::FullDrain(None));
    };
    let sequence = match actual_path.as_str() {
        "vec::Vec" => DrainSequence::Vec,
        "collections::vec_deque::VecDeque" => DrainSequence::VecDeque,
        _ => return Ok(Answer::FullDrain(None)),
    };
    let args = call
        .arg_list()
        .ok_or(Reason::NoNode)?
        .args()
        .collect::<Vec<_>>();
    let full = match args.as_slice() {
        [] => false,
        [argument] => full_range(sema, argument, &receiver)?,
        _ => false,
    };
    Ok(Answer::FullDrain(full.then_some(sequence)))
}

fn full_range(
    sema: &crate::extraction::Sema<'_>,
    argument: &ast::Expr,
    receiver: &ast::Expr,
) -> Result<bool, Reason> {
    let Some(ast::Expr::RangeExpr(range)) = crate::vector::unparen(argument.clone()) else {
        return Ok(false);
    };
    if range.op_kind() != Some(ra_ap_syntax::ast::RangeOp::Exclusive) {
        return Ok(false);
    }
    if let Some(start) = range.start() {
        let Some(ast::Expr::Literal(literal)) = crate::vector::unparen(start) else {
            return Ok(false);
        };
        let ast::LiteralKind::IntNumber(number) = literal.kind() else {
            return Ok(false);
        };
        if number.value().map_err(|_| Reason::InvalidLiteral)? != 0 {
            return Ok(false);
        }
    }
    if let Some(end) = range.end() {
        let Some(ast::Expr::MethodCallExpr(length)) = crate::vector::unparen(end) else {
            return Ok(false);
        };
        if length.name_ref().is_none_or(|name| name.text() != "len")
            || length
                .arg_list()
                .is_none_or(|args| args.args().next().is_some())
        {
            return Ok(false);
        }
        let Some(length_receiver) = length.receiver() else {
            return Err(Reason::NoNode);
        };
        let local = |expression: &ast::Expr| -> Result<Option<ra_ap_hir::Local<'_>>, Reason> {
            let Some(ast::Expr::PathExpr(path)) = crate::vector::unparen(expression.clone()) else {
                return Ok(None);
            };
            match sema.resolve_path(&path.path().ok_or(Reason::NoNode)?) {
                Some(PathResolution::Local(local)) => Ok(Some(local)),
                Some(_) => Ok(None),
                None => Err(Reason::Unresolved),
            }
        };
        let left = local(receiver)?;
        if left.is_none() || left != local(&length_receiver)? {
            return Ok(false);
        }
    }
    Ok(true)
}

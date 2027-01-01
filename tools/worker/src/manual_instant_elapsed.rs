use crate::{answer::node, definition, extraction::Sema};

use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span, Definition, Owner, Origin};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let (left, right) = if let Some(binary) = node::<ast::BinExpr>(source, span) {
        if binary.op_kind() != Some(ast::BinaryOp::ArithOp(ast::ArithOp::Sub)) {
            return Ok(Answer::Holds(false));
        }
        (
            binary.lhs().ok_or(Reason::NoNode)?,
            binary.rhs().ok_or(Reason::NoNode)?,
        )
    } else if let Some(call) = node::<ast::MethodCallExpr>(source, span) {
        if !matches!(
            crate::time_duration::standard_sub_method(sema, source, span)?,
            Answer::Holds(true)
        ) {
            return Ok(Answer::Holds(false));
        }
        let mut arguments = call.arg_list().ok_or(Reason::NoNode)?.args();
        let right = arguments.next().ok_or(Reason::NoNode)?;
        if arguments.next().is_some() {
            return Ok(Answer::Holds(false));
        }
        (call.receiver().ok_or(Reason::NoNode)?, right)
    } else {
        return Err(Reason::NoNode);
    };
    let ast::Expr::CallExpr(now) = left else {
        return Ok(Answer::Holds(false));
    };
    let Some(Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        name,
    }) = definition::call(sema, &now)
    else {
        return Ok(Answer::Holds(false));
    };
    if path != "time::Instant" || name != "now" {
        return Ok(Answer::Holds(false));
    }
    let ty = sema
        .type_of_expr(&right)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(crate::iterator_maps::canonical_type(
        sema,
        &ty,
        "time::Instant",
    )))
}

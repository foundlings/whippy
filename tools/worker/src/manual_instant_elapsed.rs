use crate::{answer::node, definition::builtin_path, extraction::Sema};
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span, Type};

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
        if call.name_ref().is_none_or(|name| name.text() != "sub") {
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
    let left_is_now = matches!(left.clone(), ast::Expr::CallExpr(ref call) if call.arg_list().is_some_and(|args| args.args().next().is_none()) && call.expr().and_then(|expr| match expr { ast::Expr::PathExpr(path) => sema.resolve_path(&path.path()?), _ => None }).is_some_and(|definition| matches!(definition, ra_ap_hir::PathResolution::Def(ModuleDef::Function(function)) if builtin_path(sema.db, ModuleDef::Function(function)).as_deref() == Some("time::Instant::now"))));
    let left_type = sema.type_of_expr(&left).ok_or(Reason::UnknownType)?.original;
    let right_type = sema.type_of_expr(&right).ok_or(Reason::UnknownType)?.original;
    if left_type.contains_unknown() || right_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let left_type = crate::types::convert(sema.db, &left_type, 4);
    let right_type = crate::types::convert(sema.db, &right_type, 4);
    let instant = |ty: &Type| matches!(ty, Type::Adt { origin: whippy_evidence::Origin::Builtin, path, .. } if path == "time::Instant");
    Ok(Answer::Holds(left_is_now && instant(&left_type) && instant(&right_type)))
}

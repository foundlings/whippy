use ra_ap_hir::{Adt, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

fn empty_referent(db: &RootDatabase, ty: Type<'_>) -> bool {
    ty.is_never() || matches!(ty.as_adt(), Some(Adt::Enum(item)) if item.variants(db).is_empty())
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    if let Some(expression) = node::<ast::Expr>(source, span)
        && let ast::Expr::PrefixExpr(prefix) = expression
        && prefix.op_kind() == Some(ast::UnaryOp::Deref)
    {
        let ty = sema
            .type_of_expr(&ast::Expr::PrefixExpr(prefix))
            .ok_or(Reason::UnknownType)?
            .adjusted;
        if ty.contains_unknown() {
            return Err(Reason::UnknownType);
        }
        return Ok(Answer::Holds(empty_referent(sema.db, ty)));
    }
    let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema.resolve_type(&written).ok_or(Reason::UnknownType)?;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some((referent, _)) = ty.as_reference() else {
        return Ok(Answer::Holds(false));
    };
    Ok(Answer::Holds(empty_referent(sema.db, referent)))
}

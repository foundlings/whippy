use ra_ap_ide_db::RootDatabase;
use ra_ap_hir::Semantics;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let info = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?;
    Ok(Answer::Holds(info.original.is_fn()))
}

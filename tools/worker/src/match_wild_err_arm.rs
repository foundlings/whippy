//! Confirm a standard Result error arm ends in a standard panic macro.

use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::{Container, Sema, typed_container};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let match_expression = call
        .syntax()
        .ancestors()
        .find_map(ast::MatchExpr::cast)
        .ok_or(Reason::NoNode)?;
    let expression = match_expression.expr().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .original;
    if typed_container(sema, &ty.strip_references()) != Some(Container::Result) {
        return Ok(Answer::Holds(false));
    }
    let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    let owner = item.module(sema.db).krate(sema.db);
    let standard_panic = owner.is_builtin(sema.db)
        && matches!(
            item.name(sema.db).as_str(),
            "panic" | "panic_2015" | "panic_2021"
        );
    Ok(Answer::Holds(standard_panic))
}

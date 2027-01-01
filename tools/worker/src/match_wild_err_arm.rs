//! Confirm a standard Result error arm ends in a standard panic macro.
use ra_ap_hir::MacroKind;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::{Container, Sema, typed_container};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let arm = crate::answer::node::<ast::MatchArm>(source, span).ok_or(Reason::NoNode)?;
    let pattern = arm.pat().ok_or(Reason::NoNode)?;
    let written = pattern.syntax().text().to_string();
    if !written.starts_with("Err(") || written.contains("::") {
        return Ok(Answer::Holds(false));
    }
    let match_expression = arm.syntax().ancestors().find_map(ast::MatchExpr::cast).ok_or(Reason::NoNode)?;
    let expression = match_expression.expr().ok_or(Reason::NoNode)?;
    let ty = sema.type_of_expr(&expression).ok_or(Reason::UnknownType)?.original;
    if typed_container(sema, &ty) != Some(Container::Result) {
        return Ok(Answer::Holds(false));
    }
    let body = arm.expr().ok_or(Reason::NoNode)?;
    let call = body.syntax().descendants().filter_map(ast::MacroCall::cast).find(|call| {
        !call.syntax().ancestors().skip(1).take_while(|ancestor| ancestor != arm.syntax()).any(|ancestor| {
            ast::Fn::can_cast(ancestor.kind()) || ast::Const::can_cast(ancestor.kind()) || ast::Static::can_cast(ancestor.kind())
        })
    });
    let Some(call) = call else { return Ok(Answer::Holds(false)); };
    let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    let owner = item.module(sema.db).krate(sema.db);
    let standard_panic = owner.is_builtin(sema.db)
        && matches!(item.kind(sema.db), MacroKind::Declarative | MacroKind::DeclarativeBuiltIn)
        && matches!(item.name(sema.db).as_str(), "panic" | "panic_2015" | "panic_2021");
    Ok(Answer::Holds(standard_panic))
}


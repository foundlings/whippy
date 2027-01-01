//! Resolve float width for directly written standard numeric macros.
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Origin, Reason, Span, Type};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    if crate::definition::origin(sema.db, item.module(sema.db).krate(sema.db)) != Origin::Builtin {
        return Ok(Answer::Type(Type::Unknown));
    }
    match item.name(sema.db).as_str() {
        "vec" => {
            let invocation = call
                .syntax()
                .ancestors()
                .find_map(ast::MacroExpr::cast)
                .ok_or(Reason::NoNode)?;
            let ty = sema
                .type_of_expr(&ast::Expr::MacroExpr(invocation))
                .ok_or(Reason::UnknownType)?
                .original;
            let element = ty.type_arguments().next().ok_or(Reason::UnknownType)?;
            let width = element.as_builtin().ok_or(Reason::UnknownType)?;
            if width.is_f32() {
                Ok(Answer::Type(Type::Float("f32".to_owned())))
            } else if width.is_f64() {
                Ok(Answer::Type(Type::Float("f64".to_owned())))
            } else {
                Ok(Answer::Type(Type::Unknown))
            }
        },
        "println" => {
            let tree = call.token_tree().ok_or(Reason::NoNode)?;
            let text = tree.syntax().text().to_string();
            let (template, _) = text.split_once(',').ok_or(Reason::UnknownNumericOrigin)?;
            if template.contains(":?") {
                Ok(Answer::Type(Type::Float("f64".to_owned())))
            } else {
                Ok(Answer::Type(Type::Unknown))
            }
        },
        _ => Ok(Answer::Type(Type::Unknown)),
    }
}

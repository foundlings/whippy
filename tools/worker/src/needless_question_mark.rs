//! Require the core constructor and equality of the entire wrapped type.
use ra_ap_hir::{Adt, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Origin, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return Ok(Answer::Holds(false));
    };
    let path = callee.path().ok_or(Reason::NoNode)?;
    let PathResolution::Def(ModuleDef::EnumVariant(variant)) =
        sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::Holds(false));
    };
    let db = sema.db;
    let enumeration = variant.parent_enum(db);
    if crate::definition::origin(db, enumeration.module(db).krate(db)) != Origin::Builtin
        || !matches!(
            (enumeration.name(db).as_str(), variant.name(db).as_str()),
            ("Option", "Some") | ("Result", "Ok")
        )
    {
        return Ok(Answer::Holds(false));
    }
    let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
    let mut argument = args.next().ok_or(Reason::NoNode)?;
    while let ast::Expr::ParenExpr(group) = argument {
        argument = group.expr().ok_or(Reason::NoNode)?;
    }
    let ast::Expr::TryExpr(question) = argument else {
        return Ok(Answer::Holds(false));
    };
    if args.next().is_some() {
        return Ok(Answer::Holds(false));
    }
    let operand = question.expr().ok_or(Reason::NoNode)?;
    let input = sema
        .type_of_expr(&operand)
        .ok_or(Reason::UnknownType)?
        .original;
    let output = sema
        .type_of_expr(&ast::Expr::CallExpr(call))
        .ok_or(Reason::UnknownType)?
        .adjusted();
    if input.contains_unknown() || output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(
        input.as_adt() == Some(Adt::Enum(enumeration)) && input == output,
    ))
}

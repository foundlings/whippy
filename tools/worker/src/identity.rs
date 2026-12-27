//! An identity conversion is a core trait call between two fully inferred types.
use crate::{answer::node, definition::builtin_trait_method};
use ra_ap_hir::{AsAssocItem, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'a> = Semantics<'a, RootDatabase>;

fn aliases_type(sema: &Sema<'_>, path: &ast::Path) -> bool {
    let Some(qualifier) = path.qualifier() else {
        return false;
    };
    let named_type = if let Some(anchor) = qualifier
        .segment()
        .and_then(|segment| segment.type_anchor())
    {
        // An explicit trait qualification names From, even if its Self type is an alias.
        if anchor.as_token().is_some() {
            return false;
        }
        anchor
            .syntax()
            .children()
            .find_map(ast::PathType::cast)
            .and_then(|ty| ty.path())
    } else {
        Some(qualifier)
    };
    named_type.is_some_and(|ty| {
        matches!(
            sema.resolve_path(&ty),
            Some(PathResolution::Def(ModuleDef::TypeAlias(alias)))
                if alias.as_assoc_item(sema.db).is_none()
        )
    })
}

fn equal_types(
    sema: &Sema<'_>,
    expression: &ast::Expr,
    input: &ast::Expr,
) -> Result<Answer, Reason> {
    let output = sema
        .type_of_expr(expression)
        .ok_or(Reason::UnknownType)?
        .original;
    let input = sema
        .type_of_expr(input)
        .ok_or(Reason::UnknownType)?
        .original;
    if output.contains_unknown() || input.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(output == input))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    if let Some(call) = node::<ast::MethodCallExpr>(source, span) {
        let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
        if function.name(sema.db).as_str() != "into"
            || !builtin_trait_method(sema.db, function, "convert::Into")
        {
            return Ok(Answer::Holds(false));
        }
        let input = call.receiver().ok_or(Reason::NoNode)?;
        return equal_types(sema, &ast::Expr::MethodCallExpr(call), &input);
    }

    let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return Ok(Answer::Holds(false));
    };
    let path = callee.path().ok_or(Reason::NoNode)?;
    let PathResolution::Def(ModuleDef::Function(function)) =
        sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::Holds(false));
    };
    if function.name(sema.db).as_str() != "from"
        || !builtin_trait_method(sema.db, function, "convert::From")
        || aliases_type(sema, &path)
    {
        return Ok(Answer::Holds(false));
    }
    let mut arguments = call.arg_list().ok_or(Reason::NoNode)?.args();
    let input = arguments.next().ok_or(Reason::NoNode)?;
    if arguments.next().is_some() {
        return Ok(Answer::Holds(false));
    }
    equal_types(sema, &ast::Expr::CallExpr(call), &input)
}

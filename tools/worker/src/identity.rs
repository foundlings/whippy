//! An identity conversion is a core trait call between two fully inferred types.
use crate::{
    answer::node,
    definition::{self, builtin_trait_method},
    extraction::{self, Container},
};
use ra_ap_hir::{AsAssocItem, CallableKind, Function, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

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

fn equal_fallible_types(
    sema: &Sema<'_>,
    expression: &ast::Expr,
    input: &ast::Expr,
) -> Result<Answer, Reason> {
    let output = sema
        .type_of_expr(expression)
        .ok_or(Reason::UnknownType)?
        .original;
    if output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if extraction::typed_container(sema, &output) != Some(Container::Result) {
        return Ok(Answer::Holds(false));
    }
    let success = output
        .type_arguments()
        .next()
        .ok_or(Reason::UnknownType)?;
    let input = sema
        .type_of_expr(input)
        .ok_or(Reason::UnknownType)?
        .original;
    if input.contains_unknown() || success.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(success == input))
}

fn core_conversion(sema: &Sema<'_>, function: Function) -> bool {
    let owner = match function.name(sema.db).as_str() {
        "into" => "convert::Into",
        "from" => "convert::From",
        "try_into" => "convert::TryInto",
        "try_from" => "convert::TryFrom",
        _ => return false,
    };
    builtin_trait_method(sema.db, function, owner)
}

fn fallible(function: Function, sema: &Sema<'_>) -> bool {
    matches!(function.name(sema.db).as_str(), "try_into" | "try_from")
}

fn mapping(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<Answer, Reason> {
    let method = call.name_ref().ok_or(Reason::NoNode)?;
    let mut arguments = call.arg_list().ok_or(Reason::NoNode)?.args();
    let mut argument = arguments.next().ok_or(Reason::NoNode)?;
    while let ast::Expr::ParenExpr(group) = argument {
        argument = group.expr().ok_or(Reason::NoNode)?;
    }
    if !matches!(argument, ast::Expr::PathExpr(_)) || arguments.next().is_some() {
        return Ok(Answer::Holds(false));
    }
    let owner = match method.text() {
        "map" | "map_err" => "result::Result",
        "map_break" | "map_continue" => "ops::control_flow::ControlFlow",
        _ => return Ok(Answer::Holds(false)),
    };
    let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    let standard_map = matches!(
        definition::method(sema, call),
        Some(Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, .. })
            if path == owner || (method.text() == "map" && path == "option::Option")
    ) || (method.text() == "map"
        && builtin_trait_method(sema.db, function, "iter::traits::iterator::Iterator"));
    if !standard_map {
        return Ok(Answer::Holds(false));
    }
    let callable = sema
        .resolve_expr_as_callable(&argument)
        .ok_or(Reason::Unresolved)?;
    let CallableKind::Function(conversion) = callable.kind() else {
        return Ok(Answer::Holds(false));
    };
    if !core_conversion(sema, conversion) {
        return Ok(Answer::Holds(false));
    }
    let parameters = callable.params(sema.db);
    let [parameter] = parameters.as_slice() else {
        return Ok(Answer::Holds(false));
    };
    let input = parameter.ty();
    let output = callable.return_type(sema.db);
    if input.contains_unknown() || output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(*input == output))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    if let Some(call) = node::<ast::MethodCallExpr>(source, span) {
        if matches!(
            call.name_ref().ok_or(Reason::NoNode)?.text(),
            "map" | "map_err" | "map_break" | "map_continue"
        ) {
            return mapping(sema, &call);
        }
        let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
        if !matches!(function.name(sema.db).as_str(), "into" | "try_into")
            || !core_conversion(sema, function)
        {
            return Ok(Answer::Holds(false));
        }
        let input = call.receiver().ok_or(Reason::NoNode)?;
        let expression = ast::Expr::MethodCallExpr(call);
        return if fallible(function, sema) {
            equal_fallible_types(sema, &expression, &input)
        } else {
            equal_types(sema, &expression, &input)
        };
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
    if !matches!(function.name(sema.db).as_str(), "from" | "try_from")
        || !core_conversion(sema, function)
        || aliases_type(sema, &path)
    {
        return Ok(Answer::Holds(false));
    }
    let mut arguments = call.arg_list().ok_or(Reason::NoNode)?.args();
    let input = arguments.next().ok_or(Reason::NoNode)?;
    if arguments.next().is_some() {
        return Ok(Answer::Holds(false));
    }
    let expression = ast::Expr::CallExpr(call);
    if fallible(function, sema) {
        equal_fallible_types(sema, &expression, &input)
    } else {
        equal_types(sema, &expression, &input)
    }
}

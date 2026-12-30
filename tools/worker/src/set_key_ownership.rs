//! Identify owned keys that standard HashSet removal can borrow directly.
use crate::{
    definition,
    extraction::Sema,
    implicit_clone::{Conversion, builtin_type},
    vector::unparen,
};
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasGenericArgs};
use whippy_evidence::{Definition, Origin, Owner, Reason};

fn parent(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.ancestors()
        .skip(1)
        .find(|parent| !ast::ParenExpr::can_cast(parent.kind()))
}

pub(crate) fn check(
    sema: &Sema<'_>,
    conversion_call: &ast::MethodCallExpr,
    parent_node: &SyntaxNode,
    conversion: Conversion,
) -> Result<bool, Reason> {
    if !matches!(
        conversion,
        Conversion::Owned | Conversion::String | Conversion::Vector
    ) {
        return Ok(false);
    }
    let Some(borrow) = ast::RefExpr::cast(parent_node.clone()) else {
        return Ok(false);
    };
    if borrow.mut_token().is_some() || borrow.raw_token().is_some() {
        return Ok(false);
    }
    let Some(arguments) = parent(borrow.syntax()).and_then(ast::ArgList::cast) else {
        return Ok(false);
    };
    let Some(remove) = arguments
        .syntax()
        .parent()
        .and_then(ast::MethodCallExpr::cast)
    else {
        return Ok(false);
    };
    if remove.generic_arg_list().is_some()
        || !matches!(definition::method(sema, &remove), Some(Definition::Method {
            owner: Owner::Inherent { origin: Origin::Builtin, path },
            name,
        }) if path == "collections::hash::set::HashSet" && name == "remove")
    {
        return Ok(false);
    }
    let receiver = remove.receiver().ok_or(Reason::NoNode)?;
    let receiver = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    let key = receiver
        .type_arguments()
        .next()
        .ok_or(Reason::UnknownType)?;
    let owned = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(conversion_call.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    if key != owned {
        return Ok(false);
    }
    let Some(input) = conversion_call.receiver().and_then(unparen) else {
        return Err(Reason::NoNode);
    };
    let input = sema
        .type_of_expr(&input)
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    let compatible = match builtin_type(sema, &key).as_deref() {
        Some("string::String") => input.is_str(),
        Some("vec::Vec") => {
            let element = key.type_arguments().next().ok_or(Reason::UnknownType)?;
            input
                .as_slice()
                .or_else(|| input.as_array(sema.db).map(|(ty, _)| ty))
                == Some(element)
        },
        _ => false,
    };
    Ok(compatible)
}

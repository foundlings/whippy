//! Confirm an allocated UTF-8 String is immediately coerced to a shared str.
use crate::{definition, extraction::Sema, implicit_clone::Conversion, vector::unparen};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::{Definition, Origin, Owner, Reason};

fn parent(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.ancestors()
        .skip(1)
        .find(|parent| !ast::ParenExpr::can_cast(parent.kind()))
}

fn builtin_method(
    found: Option<Definition>,
    expected_owner: &str,
    expected_names: &[&str],
) -> bool {
    matches!(found, Some(Definition::Method {
        owner: Owner::Inherent { origin: Origin::Builtin, path },
        name,
    }) if path == expected_owner && expected_names.contains(&name.as_str()))
}

pub(crate) fn check(
    sema: &Sema<'_>,
    conversion_call: &ast::MethodCallExpr,
    parent_node: &SyntaxNode,
    conversion: Conversion,
) -> Result<bool, Reason> {
    if !matches!(conversion, Conversion::Owned | Conversion::Vector) {
        return Ok(false);
    }
    let Some(call) = ast::ArgList::cast(parent_node.clone())
        .and_then(|args| args.syntax().parent())
        .and_then(ast::CallExpr::cast)
    else {
        return Ok(false);
    };
    if !builtin_method(
        definition::call(sema, &call),
        "string::String",
        &["from_utf8"],
    ) {
        return Ok(false);
    }
    let Some(extract) = parent(call.syntax()).and_then(ast::MethodCallExpr::cast) else {
        return Ok(false);
    };
    if !extract
        .receiver()
        .and_then(unparen)
        .is_some_and(|value| value.syntax() == call.syntax())
        || !builtin_method(
            definition::method(sema, &extract),
            "result::Result",
            &["unwrap", "expect"],
        )
    {
        return Ok(false);
    }
    let Some(borrow) = parent(extract.syntax()).and_then(ast::RefExpr::cast) else {
        return Ok(false);
    };
    if borrow.mut_token().is_some() || borrow.raw_token().is_some() {
        return Ok(false);
    }
    let receiver = conversion_call.receiver().ok_or(Reason::NoNode)?;
    let input = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    let input = input.strip_references();
    if !(input.is_slice() || input.is_array()) {
        return Ok(false);
    }
    let borrowed = sema
        .type_of_expr(&ast::Expr::RefExpr(borrow))
        .ok_or(Reason::UnknownType)?;
    Ok(borrowed
        .adjusted()
        .as_reference_inner()
        .is_some_and(|inner| inner.is_str()))
}

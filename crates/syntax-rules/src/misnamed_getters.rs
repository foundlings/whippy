use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};
use crate::{
    item_span,
    method_signature::{Receiver, bare_name, only_receiver, same_tokens},
    method_types::{Declaration, WrittenTypes},
};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::misnamed_getters",
    groups: &["clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(
    function: &ast::Fn,
    implementation: &ast::Impl,
    name: &str,
    types: &WrittenTypes,
) -> Option<Candidate> {
    let method = function.name()?;
    let name_text = method.text();
    let name_text = match only_receiver(function)? {
        Receiver::Mutable => name_text.strip_suffix("_mut")?,
        Receiver::Value | Receiver::Shared => name_text,
    };
    let expected = if function.unsafe_token().is_some() {
        name_text.strip_suffix("_unchecked").unwrap_or(name_text)
    } else {
        name_text
    };
    let expr = tail(&function.body()?)?;
    let expr = if let ast::Expr::BlockExpr(block) = &expr
        && block.unsafe_token().is_some()
    {
        tail(block)?
    } else {
        expr
    };
    let expr = if let ast::Expr::RefExpr(reference) = expr {
        reference.expr()?
    } else {
        expr
    };
    let ast::Expr::FieldExpr(field) = expr else {
        return None;
    };
    let used = field.name_ref()?;
    if used.text() == expected {
        return None;
    }
    let declaration = field_owner(&field.expr()?, implementation.syntax(), name, types)?;
    let used_type = field_type(declaration, used.text())?;
    let expected_type = field_type(declaration, expected)?;
    same_tokens(used_type.syntax(), expected_type.syntax()).then_some(Candidate {
        lint: &LINT,
        range: item_span(function.syntax())?,
        message: "getter function appears to return the wrong field",
    })
}

fn tail(block: &ast::BlockExpr) -> Option<ast::Expr> {
    let statements = block.stmt_list()?;
    if statements.statements().next().is_some() {
        return None;
    }
    statements.tail_expr()
}

fn field_type(declaration: &Declaration, wanted: &str) -> Option<ast::Type> {
    let field = declaration
        .fields
        .iter()
        .find(|field| field.name().is_some_and(|name| name.text() == wanted))?;
    if field
        .attrs()
        .any(|attr| matches!(attr.simple_name().as_deref(), Some("cfg" | "cfg_attr")))
    {
        return None;
    }
    field.ty()
}

fn field_owner<'a>(
    expr: &ast::Expr,
    scope: &SyntaxNode,
    root: &str,
    types: &'a WrittenTypes,
) -> Option<&'a Declaration> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "follow only direct self field chains"
    )]
    match expr {
        ast::Expr::PathExpr(path) if path.path()?.as_single_name_ref()?.text() == "self" => {
            types.declaration(scope, root)
        },
        ast::Expr::FieldExpr(field) => {
            let declaration = field_owner(&field.expr()?, scope, root, types)?;
            let ty = field_type(declaration, field.name_ref()?.text())?;
            let ty = if let ast::Type::RefType(reference) = ty {
                reference.ty()?
            } else {
                ty
            };
            let name = bare_name(&ty)?;
            types.declaration(scope, &name)
        },
        _ => None,
    }
}

#[cfg(test)]
#[path = "tests/misnamed_getters.rs"]
mod tests;

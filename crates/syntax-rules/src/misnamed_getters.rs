use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs, HasGenericArgs, HasGenericParams, HasName},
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
    let base = field.expr()?;
    let used_type;
    let expected_type;
    if is_self(&base) {
        let mut declarations = vec![types.declaration(implementation.syntax(), name)?];
        if let Some(target) = deref_target(
            implementation.syntax(),
            name,
            only_receiver(function)?,
            types,
        ) {
            declarations.push(target);
        }
        used_type = resolved_field_type(&declarations, used.text())?;
        expected_type = resolved_field_type(&declarations, expected)?;
    } else {
        let declaration = field_owner(&base, implementation.syntax(), name, types)?;
        used_type = field_type(declaration, used.text())?;
        expected_type = field_type(declaration, expected)?;
    }
    same_tokens(used_type.syntax(), expected_type.syntax()).then_some(Candidate {
        lint: &LINT,
        range: item_span(function.syntax())?,
        message: "getter function appears to return the wrong field",
    })
}

fn is_self(expr: &ast::Expr) -> bool {
    matches!(expr, ast::Expr::PathExpr(path) if path.path().and_then(|path| path.as_single_name_ref()).is_some_and(|name| name.text() == "self"))
}

fn resolved_field_type(declarations: &[&Declaration], wanted: &str) -> Option<ast::Type> {
    let declaration = declarations.iter().rev().find(|declaration| {
        declaration
            .fields
            .iter()
            .any(|field| field.name().is_some_and(|name| name.text() == wanted))
    })?;
    field_type(declaration, wanted)
}

fn deref_target<'a>(
    origin: &SyntaxNode,
    root: &str,
    receiver: Receiver,
    types: &'a WrittenTypes,
) -> Option<&'a Declaration> {
    let root_declaration = types.declaration(origin, root)?;
    if root_declaration.generic
        || root_declaration
            .attributes
            .iter()
            .any(|attr| matches!(attr.simple_name().as_deref(), Some("cfg" | "cfg_attr")))
    {
        return None;
    }
    let implementation_matches = |wanted: &str| {
        types
            .implementations(origin, root)
            .iter()
            .filter(|implementation| {
                if implementation.generic_param_list().is_some()
                    || implementation.attrs().any(|attr| {
                        matches!(attr.simple_name().as_deref(), Some("cfg" | "cfg_attr"))
                    })
                {
                    return false;
                }
                let Some(self_ty) = implementation.self_ty() else {
                    return false;
                };
                if bare_name(&self_ty).as_deref() != Some(root) {
                    return false;
                }
                let Some(ast::Type::PathType(trait_type)) = implementation.trait_() else {
                    return false;
                };
                let Some(path) = trait_type.path() else {
                    return false;
                };
                path.segment().is_some_and(|segment| segment.generic_arg_list().is_none())
                    && types.standard_path(origin, &path, wanted, "ops")
                    && !crate::spelling(path.syntax(), &["alloc", "::", "ops", "::", wanted])
                    && !crate::spelling(path.syntax(), &["::", "alloc", "::", "ops", "::", wanted])
            })
            .collect::<Vec<_>>()
    };
    let deref = implementation_matches("Deref");
    if deref.len() != 1 {
        return None;
    }
    let implementation = deref[0];
    let target = target_name(implementation)?;
    if receiver == Receiver::Mutable {
        let deref_mut = implementation_matches("DerefMut");
        if deref_mut.len() != 1 {
            return None;
        }
    }
    let declaration = types.declaration(origin, &target)?;
    if declaration.generic
        || declaration
            .attributes
            .iter()
            .any(|attr| matches!(attr.simple_name().as_deref(), Some("cfg" | "cfg_attr")))
    {
        return None;
    }
    Some(declaration)
}

fn target_name(implementation: &ast::Impl) -> Option<String> {
    let items = implementation.assoc_item_list()?;
    let mut targets = items.assoc_items().filter_map(|item| match item {
        ast::AssocItem::TypeAlias(alias)
            if alias.name().is_some_and(|name| name.text() == "Target") =>
        { Some(alias) },
        _ => None,
    });
    let alias = targets.next()?;
    if targets.next().is_some()
        || alias.attrs().any(|attr| {
            matches!(attr.simple_name().as_deref(), Some("cfg" | "cfg_attr"))
        })
    {
        return None;
    }
    let ty = alias.ty()?;
    let path = crate::method_signature::base_path(&ty)?;
    if path.segment()?.generic_arg_list().is_some() {
        return None;
    }
    bare_name(&ty)
}

fn tail(block: &ast::BlockExpr) -> Option<ast::Expr> {
    let statements = block.stmt_list()?;
    if statements.statements().next().is_some() {
        return None;
    }
    statements.tail_expr()
}

fn field_type(declaration: &Declaration, wanted: &str) -> Option<ast::Type> {
    let mut fields = declaration
        .fields
        .iter()
        .filter(|field| field.name().is_some_and(|name| name.text() == wanted));
    let field = fields.next()?;
    if fields.next().is_some() {
        return None;
    }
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

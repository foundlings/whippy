use ra_ap_syntax::{
    AstNode,
    ast::{self, HasGenericParams, HasTypeBounds},
};

/// Return the minimum Rust version for a simple record constructor that can be const.
#[must_use]
pub(crate) fn minimum(function: &ast::Fn) -> Option<(u32, u32)> {
    if function.param_list()?.params().next().is_some()
        || function.ret_type()?.ty()?.syntax().text().to_string() != "Self"
        || function.param_list()?.self_param().is_some()
        || function.abi().is_some()
        || function.generic_param_list().is_some()
        || function.where_clause().is_some()
        || function.body()?.stmt_list()?.statements().next().is_some()
        || !simple_record_body(function.body()?.stmt_list()?.tail_expr()?)
    {
        return None;
    }

    let implementation = ast::Impl::cast(function.syntax().parent()?.parent()?)?;
    if implementation.trait_().is_some() || implementation.where_clause().is_some() {
        return None;
    }
    let mut minimum = (1, 46);
    for param in implementation
        .generic_param_list()
        .into_iter()
        .flat_map(|list| list.generic_params())
    {
        let ty = match param {
            ast::GenericParam::TypeParam(ty) => ty,
            ast::GenericParam::LifetimeParam(_) => continue,
            ast::GenericParam::ConstParam(_) => return None,
        };
        for bound in ty
            .type_bound_list()
            .into_iter()
            .flat_map(|list| list.bounds())
        {
            if bound.lifetime().is_some() {
                continue;
            }
            let ast::Type::PathType(path) = bound.ty()? else {
                return None;
            };
            let name = path.path()?.as_single_name_ref()?;
            if bound.question_mark_token().is_some() {
                if name.text() != "Sized" {
                    return None;
                }
            } else {
                minimum = (1, 61);
            }
        }
    }
    Some(minimum)
}

fn simple_record_body(expression: ast::Expr) -> bool {
    let ast::Expr::RecordExpr(record) = expression else {
        return false;
    };
    if record
        .path()
        .is_none_or(|path| path.syntax().text().to_string() != "Self")
    {
        return false;
    }
    let Some(fields) = record.record_expr_field_list() else {
        return false;
    };
    fields.spread().is_none()
        && fields.fields().all(|field| {
            let Some(value) = field.expr() else {
                return false;
            };
            match value {
                ast::Expr::Literal(literal) => {
                    matches!(literal.kind(), ast::LiteralKind::IntNumber(_))
                },
                ast::Expr::PathExpr(path) => path
                    .path()
                    .is_some_and(|path| path.syntax().text().to_string() == "None"),
                _ => false,
            }
        })
}

#[cfg(test)]
#[path = "tests/const_record.rs"]
mod tests;

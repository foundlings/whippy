use ra_ap_syntax::{
    AstNode,
    ast::{self, HasGenericParams, HasName, HasTypeBounds},
};

/// Return the minimum Rust version for a simple record constructor that can be const.
#[must_use]
pub(crate) fn minimum(function: &ast::Fn) -> Option<(u32, u32)> {
    let inputs = function.param_list()?;
    let mut parameters = inputs.params();
    let parameter = parameters.next();
    let has_parameter = parameter.is_some();
    if parameters.next().is_some()
        || function.ret_type()?.ty()?.syntax().text().to_string() != "Self"
        || function.param_list()?.self_param().is_some()
        || function.abi().is_some()
        || function.generic_param_list().is_some()
        || function.where_clause().is_some()
        || function.body()?.stmt_list()?.statements().next().is_some()
        || !simple_record_body(function.body()?.stmt_list()?.tail_expr()?, parameter)
    {
        return None;
    }

    let implementation = ast::Impl::cast(function.syntax().parent()?.parent()?)?;
    if (has_parameter && implementation.generic_param_list().is_some())
        || implementation.trait_().is_some()
        || implementation.where_clause().is_some()
    {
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

fn simple_record_body(expression: ast::Expr, parameter: Option<ast::Param>) -> bool {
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
    if fields.spread().is_some() {
        return false;
    }
    let parameter_name = parameter.as_ref().and_then(|parameter| {
        if matches!(parameter.ty()?, ast::Type::RefType(_)) {
            return None;
        }
        let ast::Pat::IdentPat(pattern) = parameter.pat()? else {
            return None;
        };
        if pattern.ref_token().is_some() || pattern.pat().is_some() {
            return None;
        }
        Some(pattern.name()?.text().to_string())
    });
    let mut moved_argument_fields = 0;
    fields.fields().all(|field| {
        let Some(value) = field.expr() else {
            return false;
        };
        match value {
            ast::Expr::Literal(literal) => {
                matches!(literal.kind(), ast::LiteralKind::IntNumber(_))
            },
            ast::Expr::PathExpr(path) => {
                let Some(path) = path.path() else {
                    return false;
                };
                let text = path.syntax().text().to_string();
                if text == "None" {
                    return true;
                }
                if parameter_name.as_deref() == Some(text.as_str()) && path.qualifier().is_none() {
                    moved_argument_fields += 1;
                    return true;
                }
                false
            },
            _ => false,
        }
    }) && match parameter_name {
        Some(_) => moved_argument_fields == 1,
        None => parameter.is_none(),
    }
}

#[cfg(test)]
#[path = "tests/const_record.rs"]
mod tests;

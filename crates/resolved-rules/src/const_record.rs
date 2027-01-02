use ra_ap_syntax::{AstNode, SyntaxKind, ast};

/// Return the minimum Rust version for a simple record constructor that can be const.
#[must_use]
pub(crate) fn minimum(function: &ast::Fn) -> Option<(u32, u32)> {
    if function.param_list()?.params().next().is_some()
        || function.return_type()?.ty()?.syntax().text().to_string() != "Self"
        || !simple_record_body(function.body()?.tail_expr()?)
    {
        return None;
    }

    let implementation = function.syntax().ancestors().find_map(ast::Impl::cast)?;
    if implementation.trait_().is_some() {
        return None;
    }

    let generic_lists = implementation
        .generic_param_list()
        .into_iter()
        .chain(function.generic_param_list());
    let generic_text = generic_lists
        .map(|params| params.syntax().text().to_string())
        .collect::<Vec<_>>();
    if generic_text.iter().any(|params| params.contains("const ")) {
        return None;
    }
    let has_positive_trait_bound = generic_text.iter().any(|params| {
        params
            .split('<')
            .skip(1)
            .flat_map(|param| param.split(','))
            .filter_map(|param| param.split_once(':').map(|(_, bounds)| bounds))
            .flat_map(|bounds| bounds.split('+'))
            .map(str::trim)
            .any(|bound| !bound.is_empty() && !bound.starts_with('?') && !bound.starts_with('\''))
    });
    Some(if has_positive_trait_bound {
        (1, 61)
    } else {
        (1, 46)
    })
}

fn simple_record_body(expression: ast::Expr) -> bool {
    let ast::Expr::RecordExpr(record) = expression else {
        return false;
    };
    if record.path().is_none_or(|path| path.syntax().text().to_string() != "Self") {
        return false;
    }
    let Some(fields) = record.record_expr_field_list() else {
        return false;
    };
    fields.record_expr_fields().all(|field| {
        let Some(value) = field.expr() else {
            return false;
        };
        match value {
            ast::Expr::Literal(literal) => literal
                .syntax()
                .children_with_tokens()
                .filter_map(ra_ap_syntax::NodeOrToken::into_token)
                .any(|token| token.kind() == SyntaxKind::INT_NUMBER),
            ast::Expr::PathExpr(path) => path.path().is_some_and(|path| {
                path.syntax().text().to_string() == "None"
            }),
            _ => false,
        }
    })
}

#[cfg(test)]
#[path = "tests/const_record.rs"]
mod tests;

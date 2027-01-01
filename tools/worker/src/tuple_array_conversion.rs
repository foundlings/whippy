//! Semantic guard for direct written tuple/array projection conversions.
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let destination = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .original;
    if destination.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some(elements) = written_elements(&expression) else {
        return Ok(Answer::Holds(false));
    };
    let Some(first) = elements.first() else {
        return Ok(Answer::Holds(false));
    };
    if matches!(first, ast::Expr::PathExpr(_)) {
        return crate::tuple_array_bindings::matches(sema, &elements, &destination)
            .map(Answer::Holds);
    }
    let Some((base, first_index, source_is_tuple)) = projection(first) else {
        return Ok(Answer::Holds(false));
    };
    if first_index != 0 || !matches!(base, ast::Expr::PathExpr(_)) {
        return Ok(Answer::Holds(false));
    }
    for (expected, element) in elements.iter().enumerate() {
        let Some((current_base, index, tuple_source)) = projection(element) else {
            return Ok(Answer::Holds(false));
        };
        if expected != index
            || tuple_source != source_is_tuple
            || current_base.syntax().text() != base.syntax().text()
        {
            return Ok(Answer::Holds(false));
        }
    }
    let source_type = sema
        .type_of_expr(&base)
        .ok_or(Reason::UnknownType)?
        .original;
    if source_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let source_type = source_type.strip_references();
    let destination = destination.strip_references();
    let inner = if source_is_tuple {
        let Some((element, _)) = destination.as_array(sema.db) else {
            return Ok(Answer::Holds(false));
        };
        let fields = source_type.tuple_fields(sema.db);
        if fields.len() != elements.len() || fields.iter().any(|field| field != &element) {
            return Ok(Answer::Holds(false));
        }
        element
    } else {
        let Some((element, length)) = source_type.as_array(sema.db) else {
            return Ok(Answer::Holds(false));
        };
        let fields = destination.tuple_fields(sema.db);
        if length != elements.len()
            || fields.len() != elements.len()
            || fields.iter().any(|field| field != &element)
        {
            return Ok(Answer::Holds(false));
        }
        element
    };
    Ok(Answer::Holds(inner.is_copy(sema.db)))
}

fn written_elements(expression: &ast::Expr) -> Option<Vec<ast::Expr>> {
    match expression {
        ast::Expr::ArrayExpr(array) if array.semicolon_token().is_none() => {
            Some(array.exprs().collect())
        },
        ast::Expr::TupleExpr(tuple) => Some(tuple.fields().collect()),
        _ => None,
    }
}

fn projection(expression: &ast::Expr) -> Option<(ast::Expr, usize, bool)> {
    match expression {
        ast::Expr::FieldExpr(field) => {
            let Ok(index) = field.name_ref()?.text().parse::<usize>() else {
                return None;
            };
            Some((field.expr()?, index, true))
        },
        ast::Expr::IndexExpr(index) => {
            let ast::Expr::Literal(literal) = index.index()? else {
                return None;
            };
            let ast::LiteralKind::IntNumber(number) = literal.kind() else {
                return None;
            };
            let Ok(value) = number.value() else {
                return None;
            };
            let Ok(position) = usize::try_from(value) else {
                return None;
            };
            Some((index.base()?, position, false))
        },
        _ => None,
    }
}

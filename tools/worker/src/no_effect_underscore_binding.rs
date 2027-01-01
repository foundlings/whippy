use ra_ap_hir::{Local, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, TextSize, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

pub(crate) fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let name = node::<ast::Name>(source, span).ok_or(Reason::NoNode)?;
    let binding = name
        .syntax()
        .ancestors()
        .find_map(ast::IdentPat::cast)
        .ok_or(Reason::NoNode)?;
    let statement = binding
        .syntax()
        .ancestors()
        .find_map(ast::LetStmt::cast)
        .ok_or(Reason::NoNode)?;
    let Some(initializer) = statement.initializer() else {
        return Ok(Answer::Holds(false));
    };
    if statement.let_else().is_some() {
        return Ok(Answer::Holds(false));
    }
    let spelling = name.text();
    let normalized = spelling.strip_prefix("r#").unwrap_or(&spelling);
    if !normalized.starts_with('_') || normalized.starts_with("__") {
        return Ok(Answer::Holds(false));
    }
    let Some(local) = sema.to_def(&binding) else {
        return Err(Reason::Unresolved);
    };
    if has_later_use(
        sema,
        &statement.syntax().parent().ok_or(Reason::NoNode)?,
        local,
        &spelling,
        statement.syntax().text_range().end(),
    )? {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(inert(sema, &initializer)?))
}

fn has_later_use(
    sema: &Semantics<'_, RootDatabase>,
    source: &ra_ap_syntax::SyntaxNode,
    local: Local<'_>,
    spelling: &str,
    after: TextSize,
) -> Result<bool, Reason> {
    for path in source.descendants().filter_map(ast::PathExpr::cast) {
        if path.syntax().text_range().start() < after {
            continue;
        }
        if let Some(PathResolution::Local(found)) =
            sema.resolve_path(&path.path().ok_or(Reason::NoNode)?)
        {
            if found == local {
                return Ok(true);
            }
        }
    }
    Ok(source
        .descendants()
        .filter_map(ast::MacroCall::cast)
        .any(|call| {
            call.syntax().text_range().start() >= after
                && call.syntax().text().to_string().contains(spelling)
        }))
}

fn inert(sema: &Semantics<'_, RootDatabase>, expression: &ast::Expr) -> Result<bool, Reason> {
    match expression {
        ast::Expr::Literal(_) | ast::Expr::ClosureExpr(_) => Ok(true),
        ast::Expr::RecordExpr(record) => {
            let ty = sema
                .type_of_expr(expression)
                .ok_or(Reason::UnknownType)?
                .original;
            if crate::needs_drop::of_type(sema, &ty)? {
                return Ok(false);
            }
            let Some(fields) = record.record_expr_field_list() else {
                return Ok(false);
            };
            if fields.spread().is_some() {
                return Ok(false);
            }
            for field in fields.fields() {
                if !inert(sema, &field.expr().ok_or(Reason::NoNode)?)? {
                    return Ok(false);
                }
            }
            Ok(true)
        },
        ast::Expr::IndexExpr(index) => {
            let mut operands = index.syntax().children().filter_map(ast::Expr::cast);
            let Some(ast::Expr::ArrayExpr(array)) = operands.next() else {
                return Ok(false);
            };
            let Some(ast::Expr::Literal(literal)) = operands.next() else {
                return Ok(false);
            };
            let Some(value) = literal
                .syntax()
                .first_token()
                .and_then(|token| token.text().parse::<usize>().ok())
            else {
                return Ok(false);
            };
            let elements = array
                .exprs()
                .map(|element| inert(sema, &element))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(value < elements.len() && elements.into_iter().all(|element| element))
        },
        _ => Ok(false),
    }
}

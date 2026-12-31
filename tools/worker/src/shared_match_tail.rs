//! Confirm shared tail names resolve the same way and moving the tail preserves local drop order.
use ra_ap_hir::{Field, Function, PathResolution, TupleField};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, extraction::Sema, needs_drop};

#[derive(PartialEq, Eq)]
enum Reference<'db> {
    Path(PathResolution<'db>),
    Method(Function),
    Field(Field),
    TupleField(TupleField<'db>),
}

fn references<'db>(sema: &Sema<'db>, tail: &ast::Expr) -> Result<Vec<Reference<'db>>, Reason> {
    tail.syntax()
        .descendants()
        .filter_map(|node| {
            if let Some(path) = ast::PathType::cast(node.clone()) {
                return Some(
                    path.path()
                        .and_then(|path| sema.resolve_path(&path))
                        .map(Reference::Path),
                );
            }
            #[expect(
                clippy::wildcard_enum_match_arm,
                reason = "Only paths, method calls and fields contribute resolved references here"
            )]
            match ast::Expr::cast(node)? {
                ast::Expr::PathExpr(path) => Some(
                    path.path()
                        .and_then(|path| sema.resolve_path(&path))
                        .map(Reference::Path),
                ),
                ast::Expr::MethodCallExpr(call) => {
                    Some(sema.resolve_method_call(&call).map(Reference::Method))
                },
                ast::Expr::FieldExpr(field) => Some(
                    sema.resolve_field(&field)
                        .map(|field| field.either(Reference::Field, Reference::TupleField)),
                ),
                _ => None,
            }
        })
        .map(|resolved| resolved.ok_or(Reason::Unresolved))
        .collect()
}

fn has_ordered_drop(sema: &Sema<'_>, statements: &ast::StmtList) -> Result<bool, Reason> {
    for statement in statements.statements() {
        if let ast::Stmt::LetStmt(binding) = statement {
            let pattern = binding.pat().ok_or(Reason::NoNode)?;
            let ty = sema
                .type_of_pat(&pattern)
                .ok_or(Reason::UnknownType)?
                .original;
            if needs_drop::of_type(sema, &ty)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::MatchExpr>(source, span).ok_or(Reason::NoNode)?;
    let mut first = None;
    for arm in expression.match_arm_list().ok_or(Reason::NoNode)?.arms() {
        let Some(ast::Expr::BlockExpr(block)) = arm.expr() else {
            return Err(Reason::NoNode);
        };
        let statements = block.stmt_list().ok_or(Reason::NoNode)?;
        if has_ordered_drop(sema, &statements)? {
            return Ok(Answer::Holds(false));
        }
        let tail = statements.tail_expr().ok_or(Reason::NoNode)?;
        let ty = sema
            .type_of_expr(&tail)
            .ok_or(Reason::UnknownType)?
            .original;
        if ty.contains_unknown() {
            return Err(Reason::UnknownType);
        }
        let resolved = (ty, references(sema, &tail)?);
        if let Some(first) = &first {
            if first != &resolved {
                return Ok(Answer::Holds(false));
            }
        } else {
            first = Some(resolved);
        }
    }
    Ok(Answer::Holds(first.is_some()))
}

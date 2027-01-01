//! Prove a written if-let forwards its Option payload or Result error.
use ra_ap_hir::Local;
use ra_ap_ide_db::{defs::Definition, search::SearchScope};
use ra_ap_syntax::{AstNode, SourceFile, TextRange, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    answer::node,
    extraction::{Container, Sema, typed_container},
    iterator_maps::local_of,
};

pub(crate) fn used_after<'db>(sema: &Sema<'db>, local: Local<'db>, branch: &impl AstNode) -> bool {
    let mut scope = sema.original_range(branch.syntax());
    let end = branch
        .syntax()
        .ancestors()
        .find(|node| ast::Fn::can_cast(node.kind()) || ast::ClosureExpr::can_cast(node.kind()))
        .map_or(scope.range.end(), |owner| {
            sema.original_range(&owner).range.end()
        });
    if end <= scope.range.end() {
        return false;
    }
    scope.range = TextRange::new(scope.range.end(), end);
    let mut found = false;
    Definition::Local(local)
        .usages(sema)
        .in_scope(&SearchScope::file_range(scope))
        .search(&mut |_, _| {
            found = true;
            true
        });
    found
}

pub fn movable_input(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    input: Span,
) -> Result<Answer, Reason> {
    let branch = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let expr = node::<ast::Expr>(source, input).ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&expr)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let movable = match typed_container(sema, &ty) {
        Some(Container::Option) => true,
        Some(Container::Result) => {
            ty.is_copy(sema.db)
                || local_of(sema, &expr)?.is_none_or(|local| !used_after(sema, local, &branch))
        },
        None => false,
    };
    Ok(Answer::Holds(movable))
}

pub fn option(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    prove(sema, source, span, Container::Option)
}

pub fn result(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    prove(sema, source, span, Container::Result)
}

fn prove(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    container: Container,
) -> Result<Answer, Reason> {
    let branch = node::<ast::IfExpr>(source, span).ok_or(Reason::NoNode)?;
    let ast::Expr::LetExpr(condition) = branch.condition().ok_or(Reason::NoNode)? else {
        return Ok(Answer::Holds(false));
    };
    let ast::Pat::TupleStructPat(pattern) = condition.pat().ok_or(Reason::NoNode)? else {
        return Ok(Answer::Holds(false));
    };
    let mut fields = pattern.fields();
    let Some(ast::Pat::IdentPat(binding)) = fields.next() else {
        return Ok(Answer::Holds(false));
    };
    if fields.next().is_some()
        || binding.pat().is_some()
        || (container == Container::Result && binding.ref_token().is_some())
        || sema.resolve_bind_pat_to_const(&binding).is_some()
    {
        return Ok(Answer::Holds(false));
    }
    // Option success bodies are retained in the rewrite. Result failures
    // must forward exactly the bound error.
    if container == Container::Result {
        let binding = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
        let success = branch.then_branch().ok_or(Reason::NoNode)?;
        let statements = success.stmt_list().ok_or(Reason::NoNode)?;
        let Some(result) = returned_argument(&statements) else {
            return Ok(Answer::Holds(false));
        };
        if local_of(sema, &result)? != Some(binding) {
            return Ok(Answer::Holds(false));
        }
    }
    let input = condition.expr().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&input)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if typed_container(sema, &ty) != Some(container) {
        return Ok(Answer::Holds(false));
    }
    let reusable = ty.is_copy(sema.db)
        || local_of(sema, &input)?.is_none_or(|local| !used_after(sema, local, &branch));
    Ok(Answer::Holds(reusable))
}

fn returned_argument(statements: &ast::StmtList) -> Option<ast::Expr> {
    let mut body = statements.statements();
    let expression = match (body.next(), statements.tail_expr()) {
        (None, tail) => tail?,
        (Some(ast::Stmt::ExprStmt(statement)), None) if body.next().is_none() => {
            statement.expr()?
        },
        _ => return None,
    };
    let ast::Expr::ReturnExpr(returning) = expression else {
        return None;
    };
    let ast::Expr::CallExpr(call) = returning.expr()? else {
        return None;
    };
    let mut arguments = call.arg_list()?.args();
    let value = arguments.next()?;
    arguments.next().is_none().then_some(value)
}

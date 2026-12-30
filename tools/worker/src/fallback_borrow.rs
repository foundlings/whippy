//! Local places whose use can interfere with moving the fallback before the map.
use std::collections::HashSet;
use ra_ap_hir::{
    Adjust, AutoBorrow, CaptureKind, ClosureCapture, Local, Mutability, PathResolution, Semantics,
};
use ra_ap_ide_db::{
    RootDatabase,
    defs::Definition,
    search::{FileReferenceNode, SearchScope},
};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, WalkEvent, ast,
    ast::{BinaryOp, UnaryOp},
};
use whippy_evidence::Reason;

type Sema<'a> = Semantics<'a, RootDatabase>;

fn path_local<'db>(sema: &Sema<'db>, path: &ast::PathExpr) -> Option<Local<'db>> {
    let PathResolution::Local(local) = sema.resolve_path(&path.path()?)? else {
        return None;
    };
    Some(local)
}

fn captures<'db>(
    sema: &Sema<'db>,
    closure: ast::ClosureExpr,
) -> Result<Vec<ClosureCapture<'db>>, Reason> {
    let info = sema
        .type_of_expr(&ast::Expr::ClosureExpr(closure))
        .ok_or(Reason::UnknownType)?;
    let closure = info.original.as_closure().ok_or(Reason::UnknownType)?;
    Ok(closure.captured_items(sema.db))
}

/// A non-Copy fallback must have no earlier use of its referenced locals.
pub fn eager(sema: &Sema<'_>, call: &SyntaxNode, fallback: &ast::Expr) -> Result<bool, Reason> {
    let info = sema.type_of_expr(fallback).ok_or(Reason::UnknownType)?;
    if info.original.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if info.original.is_copy(sema.db) {
        return Ok(false);
    }
    let mut locals = HashSet::new();
    for node in fallback.syntax().descendants() {
        if let Some(path) = ast::PathExpr::cast(node.clone()) {
            locals.extend(path_local(sema, &path));
        } else if let Some(closure) = ast::ClosureExpr::cast(node) {
            locals.extend(captures(sema, closure)?.iter().map(ClosureCapture::local));
        }
    }
    if locals.is_empty() {
        return Ok(false);
    }
    let start = call.ancestors().find(|node| {
        ast::Fn::can_cast(node.kind())
            || ast::ClosureExpr::can_cast(node.kind())
            || ast::BlockExpr::cast(node.clone()).is_some_and(|block| block.async_token().is_some())
    });
    let mut prior = sema.original_range(fallback.syntax());
    prior.range = TextRange::new(
        start.map_or(prior.range.start(), |body| body.text_range().start()),
        prior.range.start(),
    );
    // A declaration and the fallback itself do not count as earlier references.
    let end = prior.range.end();
    let scope = SearchScope::file_range(prior);
    Ok(locals.into_iter().any(|local| {
        let mut earlier_use = false;
        Definition::Local(local)
            .usages(sema)
            .in_scope(&scope)
            .search(&mut |_, reference| {
                earlier_use = reference.range.start() < end
                    && matches!(
                        reference.name,
                        FileReferenceNode::NameRef(_) | FileReferenceNode::FormatStringEntry(_, _)
                    );
                earlier_use
            });
        earlier_use
    }))
}

pub(crate) fn place_local<'db>(sema: &Sema<'db>, mut expr: ast::Expr) -> Option<Local<'db>> {
    loop {
        expr = if let ast::Expr::PathExpr(path) = expr {
            return path_local(sema, &path);
        } else if let ast::Expr::ParenExpr(paren) = expr {
            paren.expr()?
        } else if let ast::Expr::FieldExpr(field) = expr {
            field.expr()?
        } else if let ast::Expr::IndexExpr(index) = expr {
            index.base()?
        } else if let ast::Expr::PrefixExpr(deref) = expr
            && deref.op_kind() == Some(UnaryOp::Deref)
        {
            deref.expr()?
        } else {
            return None;
        };
    }
}

pub(crate) fn mutated<'db>(
    sema: &Sema<'db>,
    expr: &ast::Expr,
) -> Result<HashSet<Local<'db>>, Reason> {
    let mut locals = HashSet::new();
    let mut nodes = expr.syntax().preorder();
    while let Some(event) = nodes.next() {
        let WalkEvent::Enter(node) = event else {
            continue;
        };
        let Some(expr) = ast::Expr::cast(node) else {
            continue;
        };
        if let ast::Expr::ClosureExpr(closure) = expr {
            locals.extend(
                captures(sema, closure)?
                    .iter()
                    .filter(|capture| capture.kind() == CaptureKind::MutableRef)
                    .map(ClosureCapture::local),
            );
            nodes.skip_subtree();
            continue;
        }
        if let ast::Expr::RefExpr(reference) = &expr
            && reference.mut_token().is_some()
        {
            locals.extend(reference.expr().and_then(|place| place_local(sema, place)));
        }
        if let ast::Expr::BinExpr(binary) = &expr
            && matches!(binary.op_kind(), Some(BinaryOp::Assignment { .. }))
        {
            locals.extend(binary.lhs().and_then(|place| place_local(sema, place)));
        }
        if sema.expr_adjustments(&expr).is_some_and(|adjustments| {
            adjustments
                .iter()
                .any(|it| matches!(it.kind, Adjust::Borrow(AutoBorrow::Ref(Mutability::Mut))))
        }) {
            locals.extend(place_local(sema, expr));
        }
    }
    Ok(locals)
}

/// A lazy fallback cannot mutably borrow a local already mutated by the receiver.
pub fn lazy(sema: &Sema<'_>, receiver: &ast::Expr, fallback: &ast::Expr) -> Result<bool, Reason> {
    let receiver = mutated(sema, receiver)?;
    if receiver.is_empty() {
        return Ok(false);
    }
    Ok(!receiver.is_disjoint(&mutated(sema, fallback)?))
}

//! Whether a by-value parameter is ever given away, or only read through.
//!
//! Every use not recognised as a borrow counts as consuming, so doubt is silence.
use ra_ap_hir::{Local, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, SyntaxToken,
    ast::{self, BinaryOp, Expr, HasName, UnaryOp},
};
use whippy_evidence::{Answer, Reason, Span};
use crate::answer::node;

type Sema<'db> = Semantics<'db, RootDatabase>;

/// What a pattern does with the place it is matched against.
fn binds_by_value(sema: &Sema<'_>, pattern: &ast::Pat) -> bool {
    pattern
        .syntax()
        .descendants()
        .filter_map(ast::IdentPat::cast)
        .filter(|binding| binding.ref_token().is_none())
        // `None` and other constants look like bindings and bind nothing.
        .filter(|binding| sema.resolve_bind_pat_to_const(binding).is_none())
        .any(|binding| {
            sema.to_def(&binding)
                .is_none_or(|local: Local<'_>| !local.ty(sema.db).is_copy(sema.db))
        })
}

fn copies(sema: &Sema<'_>, expr: &Expr) -> bool {
    sema.type_of_expr(expr)
        .is_some_and(|info| info.original.is_copy(sema.db))
}

fn borrowing_method(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> bool {
    sema.resolve_method_call(call)
        .and_then(|function| function.self_param(sema.db))
        .is_some_and(|receiver| matches!(receiver.access(sema.db), ra_ap_hir::Access::Shared))
}

/// Whether the place `expr` names is only read where it is used.
pub(crate) fn borrowed(sema: &Sema<'_>, expr: &Expr) -> bool {
    let Some(parent) = expr.syntax().parent() else {
        return false;
    };
    let is = |other: Option<Expr>| other.is_some_and(|other| other.syntax() == expr.syntax());
    if let Some(paren) = ast::ParenExpr::cast(parent.clone()) {
        return borrowed(sema, &Expr::ParenExpr(paren));
    }
    // Formatting borrows what it prints.
    if ast::FormatArgsArg::can_cast(parent.kind()) {
        return true;
    }
    if let Some(reference) = ast::RefExpr::cast(parent.clone()) {
        return reference.mut_token().is_none();
    }
    if let Some(field) = ast::FieldExpr::cast(parent.clone()) {
        let outer = Expr::FieldExpr(field);
        return copies(sema, &outer) || borrowed(sema, &outer);
    }
    if let Some(index) = ast::IndexExpr::cast(parent.clone()) {
        if !is(index.base()) {
            return copies(sema, expr);
        }
        let outer = Expr::IndexExpr(index);
        return copies(sema, &outer) || borrowed(sema, &outer);
    }
    if let Some(prefix) = ast::PrefixExpr::cast(parent.clone()) {
        if prefix.op_kind() != Some(UnaryOp::Deref) {
            return false;
        }
        let outer = Expr::PrefixExpr(prefix);
        return copies(sema, &outer) || borrowed(sema, &outer);
    }
    if let Some(call) = ast::MethodCallExpr::cast(parent.clone()) {
        return is(call.receiver()) && borrowing_method(sema, &call);
    }
    if let Some(binary) = ast::BinExpr::cast(parent.clone()) {
        return matches!(binary.op_kind(), Some(BinaryOp::CmpOp(_)));
    }
    if let Some(scrutinee) = ast::MatchExpr::cast(parent.clone()) {
        return is(scrutinee.expr())
            && scrutinee.match_arm_list().is_some_and(|list| {
                list.arms()
                    .filter_map(|arm| arm.pat())
                    .all(|pattern| !binds_by_value(sema, &pattern))
            });
    }
    if let Some(condition) = ast::LetExpr::cast(parent.clone()) {
        return condition
            .pat()
            .is_some_and(|pattern| !binds_by_value(sema, &pattern));
    }
    if let Some(statement) = ast::LetStmt::cast(parent) {
        return statement
            .pat()
            .is_some_and(|pattern| !binds_by_value(sema, &pattern));
    }
    false
}

fn moved_into_closure(node: &SyntaxNode, body: &SyntaxNode) -> bool {
    node.ancestors()
        .take_while(|ancestor| ancestor != body)
        .any(|ancestor| {
            ast::ClosureExpr::cast(ancestor.clone())
                .is_some_and(|closure| closure.move_token().is_some())
                || ast::BlockExpr::cast(ancestor).is_some_and(|block| block.move_token().is_some())
        })
}

// dbg! also stringifies its input. The stringified token is not a move.
// Only trust the standard macro and a single explicit shared borrow.
fn debug_borrow(sema: &Sema<'_>, token: &SyntaxToken) -> bool {
    let Some(tree) = token.parent().and_then(ast::TokenTree::cast) else {
        return false;
    };
    let Some(call) = tree.syntax().parent().and_then(ast::MacroCall::cast) else {
        return false;
    };
    let mut tokens = tree
        .syntax()
        .children_with_tokens()
        .filter(|part| !part.kind().is_trivia());
    let Some(close) = tree.right_delimiter_token() else {
        return false;
    };
    if tokens.next().is_none()
        || !tokens
            .next()
            .is_some_and(|part| part.kind() == SyntaxKind::AMP)
        || tokens
            .next()
            .and_then(ra_ap_syntax::NodeOrToken::into_token)
            .as_ref()
            != Some(token)
    {
        return false;
    }
    let mut end = tokens.next();
    if end
        .as_ref()
        .is_some_and(|part| part.kind() == SyntaxKind::COMMA)
    {
        end = tokens.next();
    }
    if end.and_then(ra_ap_syntax::NodeOrToken::into_token) != Some(close) {
        return false;
    }
    let db = sema.db;
    sema.resolve_macro_call(&call).is_some_and(|item| {
        let krate = item.module(db).krate(db);
        krate.is_builtin(db)
            && item.name(db).as_str() == "dbg"
            && krate
                .display_name(db)
                .is_some_and(|name| name.canonical_name().as_str() == "std")
    })
}

/// Whether one written occurrence of the name leaves the parameter where it is.
/// Other macro inputs are checked through their expanded occurrences.
fn harmless(sema: &Sema<'_>, token: SyntaxToken, local: Local<'_>, body: &SyntaxNode) -> bool {
    let inside_macro = token
        .parent_ancestors()
        .any(|ancestor| ancestor.kind() == SyntaxKind::TOKEN_TREE);
    let written = token.parent_ancestors().next();
    if inside_macro && written.is_some_and(|parent| moved_into_closure(&parent, body)) {
        return false;
    }
    if inside_macro && debug_borrow(sema, &token) {
        return true;
    }
    let targets = if inside_macro {
        sema.descend_into_macros(token)
    } else {
        std::iter::once(token).collect()
    };
    targets.into_iter().all(|target| {
        // Still in a token tree: the expansion did not show what happens to it.
        if target.kind() != SyntaxKind::IDENT
            || target
                .parent()
                .is_some_and(|parent| parent.kind() == SyntaxKind::TOKEN_TREE)
        {
            return false;
        }
        let Some(path) = target.parent_ancestors().find_map(ast::PathExpr::cast) else {
            // A name that is no expression refers to something else.
            return true;
        };
        let names_it = path.path().and_then(|path| sema.resolve_path(&path))
            == Some(PathResolution::Local(local));
        !names_it
            || (!moved_into_closure(path.syntax(), body) && borrowed(sema, &Expr::PathExpr(path)))
    })
}

pub fn needless(sema: &Sema<'_>, source: &ast::SourceFile, span: Span) -> Result<Answer, Reason> {
    let binding = node::<ast::IdentPat>(source, span).ok_or(Reason::NoNode)?;
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let ty = local.ty(sema.db);
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    if local.is_mut(sema.db) || ty.is_copy(sema.db) || ty.is_reference() || ty.is_raw_ptr() {
        return Ok(Answer::Holds(false));
    }
    if crate::value_bounds::exempt(sema, &ty, &binding)? {
        return Ok(Answer::Holds(false));
    }
    let name = binding.name().ok_or(Reason::NoNode)?;
    let body = binding
        .syntax()
        .ancestors()
        .find_map(ast::Fn::cast)
        .and_then(|function| function.body())
        .ok_or(Reason::NoNode)?;
    let all_borrowed = body
        .syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| token.kind() == SyntaxKind::IDENT && token.text() == name.text())
        .all(|token| harmless(sema, token, local, body.syntax()));
    Ok(Answer::Holds(all_borrowed))
}

pub(crate) fn callback_reads(
    sema: &Sema<'_>,
    binding: &ast::IdentPat,
    local: Local<'_>,
    body: &Expr,
) -> Result<bool, Reason> {
    let name = binding.name().ok_or(Reason::NoNode)?;
    let tokens = body
        .syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| token.kind() == SyntaxKind::IDENT && token.text() == name.text());
    for token in tokens {
        if token
            .parent_ancestors()
            .take_while(|node| node != body.syntax())
            .any(|node| ast::ClosureExpr::can_cast(node.kind()))
            || matches!(body, Expr::ClosureExpr(_))
            || matches!(body, Expr::BlockExpr(block) if block.move_token().is_some())
            || !harmless(sema, token, local, body.syntax())
        {
            return Ok(false);
        }
    }
    Ok(true)
}

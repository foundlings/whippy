//! Resolve a local declarative identity macro around the standard NonNull conversion.
use crate::answer::node;
use ra_ap_hir::{MacroKind, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, NodeOrToken, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

type Sema<'a> = Semantics<'a, RootDatabase>;

fn standard_call(sema: &Sema<'_>, call: &ast::CallExpr, owner_path: &str, name: &str) -> bool {
    matches!(crate::definition::call(sema, call), Some(Definition::Method {
        owner: Owner::Inherent { origin: Origin::Builtin, path }, name: found
    }) if path == owner_path && found == name)
}

/// Follow only exact source-preserving argument forwarding, without running proc macros.
fn forwarded(sema: &Sema<'_>, mut expr: ast::Expr) -> Result<Option<ast::Expr>, Reason> {
    for _ in 0..8 {
        let Some(value) = crate::extraction::ungroup(expr) else {
            return Err(Reason::NoNode);
        };
        let ast::Expr::MacroExpr(mac) = value else {
            return Ok(Some(value));
        };
        let call = mac.macro_call().ok_or(Reason::NoNode)?;
        let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
        let db = sema.db;
        if !matches!(item.kind(db), MacroKind::Declarative)
            || item.module(db).krate(db)
                != sema.scope(call.syntax()).ok_or(Reason::Unresolved)?.krate()
        {
            return Ok(None);
        }
        let input = call.token_tree().ok_or(Reason::NoNode)?;
        let mut tokens = input
            .syntax()
            .descendants_with_tokens()
            .filter_map(NodeOrToken::into_token)
            .filter(|t| !t.kind().is_trivia());
        tokens.next().ok_or(Reason::NoNode)?;
        let mut args = tokens.collect::<Vec<_>>();
        args.pop().ok_or(Reason::NoNode)?;
        let root = sema
            .expand_macro_call(&call)
            .ok_or(Reason::Unresolved)?
            .value;
        let Some(expanded) = root
            .descendants()
            .find_map(ast::Expr::cast)
            .and_then(crate::extraction::ungroup)
        else {
            return Ok(None);
        };
        let output = expanded
            .syntax()
            .descendants_with_tokens()
            .filter_map(NodeOrToken::into_token)
            .filter(|t| !t.kind().is_trivia());
        // Macro input splits compound punctuation such as :: into separate tokens.
        let written = args.iter().map(|t| t.text()).collect::<String>();
        if output.map(|t| t.text().to_owned()).collect::<String>() != written {
            return Ok(None);
        }
        expr = expanded;
    }
    Err(Reason::Unresolved)
}

fn argument(
    sema: &Sema<'_>,
    expr: ast::Expr,
    path: &str,
    name: &str,
) -> Result<Option<ast::Expr>, Reason> {
    let Some(ast::Expr::CallExpr(call)) = forwarded(sema, expr)? else {
        return Ok(None);
    };
    if !standard_call(sema, &call, path, name) {
        return Ok(None);
    }
    let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
    let first = args.next().ok_or(Reason::NoNode)?;
    Ok(args.next().is_none().then_some(first))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expr = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Expr::BlockExpr(block)) = forwarded(sema, expr)? else {
        return Ok(Answer::Listed(None));
    };
    let list = block.stmt_list().ok_or(Reason::NoNode)?;
    if block.unsafe_token().is_none() || list.statements().next().is_some() {
        return Ok(Answer::Listed(None));
    }
    let tail = list.tail_expr().ok_or(Reason::NoNode)?;
    let Some(raw) = argument(sema, tail, "ptr::non_null::NonNull", "new_unchecked")? else {
        return Ok(Answer::Listed(None));
    };
    let Some(owned) = argument(sema, raw, "boxed::Box", "into_raw")? else {
        return Ok(Answer::Listed(None));
    };
    let Some(ast::Expr::PathExpr(path)) = forwarded(sema, owned)? else {
        return Ok(Answer::Listed(None));
    };
    let Some(name) = path.path().and_then(|p| p.as_single_name_ref()) else {
        return Ok(Answer::Listed(None));
    };
    if crate::extraction::local(sema, ast::Expr::PathExpr(path)).is_none() {
        return Ok(Answer::Listed(None));
    }
    Ok(Answer::Listed(Some(format!(
        "Box::into_non_null({})",
        name.text()
    ))))
}

//! Confirm the identity of a guarded place or a local macro expansion.
use crate::extraction::{self, Sema};
use ra_ap_syntax::{AstNode, SourceFile, TextRange, ast};
use whippy_evidence::{Answer, Reason, Span};

fn root(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::FieldExpr(field) = expr {
        expr = field.expr()?;
    }
    Some(expr)
}

pub(crate) fn projected(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<bool> {
    let owner = extraction::container(sema, call)?;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Other receivers cannot establish the tested place"
    )]
    let receiver = match call.receiver()? {
        ast::Expr::MethodCallExpr(adapter)
            if adapter.name_ref()?.text() == "as_ref"
                && extraction::container(sema, &adapter)? == owner =>
        {
            adapter.receiver()?
        },
        other => other,
    };
    if !matches!(receiver, ast::Expr::FieldExpr(_)) {
        return None;
    }
    let block = call.syntax().ancestors().find_map(ast::BlockExpr::cast)?;
    let branch = block.syntax().parent().and_then(ast::IfExpr::cast)?;
    let ast::Expr::MethodCallExpr(test) = branch.condition()? else {
        return None;
    };
    let checked = test.receiver()?;
    Some(
        branch.then_branch()? == block
            && matches!(test.name_ref()?.text(), "is_some" | "is_ok")
            && extraction::container(sema, &test)? == owner
            && checked.syntax().text() == receiver.syntax().text()
            && extraction::local(sema, root(checked)?)?
                == extraction::local(sema, root(receiver)?)?,
    )
}

pub(crate) fn in_macro(
    sema: &Sema<'_>,
    source: &SourceFile,
    file: ra_ap_vfs::FileId,
    query: Span,
    site: Span,
) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MacroCall>(source, query).ok_or(Reason::NoNode)?;
    let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    let range = TextRange::new(site.start.into(), site.end.into());
    if query.start <= site.start && site.end <= query.end {
        return Ok(Answer::Holds(
            formatted(sema, &call, source, site) == Some(true),
        ));
    }
    let Some(def) = crate::macro_scope::local(sema, item, file) else {
        return Ok(Answer::Holds(false));
    };
    let tree = def.token_tree().ok_or(Reason::NoNode)?;
    let expansion = sema.expand_macro_call(&call).ok_or(Reason::Unresolved)?;
    let found = expansion
        .value
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .any(|method| {
            method.name_ref().is_some_and(|name| {
                name.text() == "unwrap"
                    && name
                        .syntax()
                        .first_token()
                        .and_then(|token| crate::template::mapped(sema, file, &tree, &token))
                        .is_some_and(|token| range.contains_range(token.text_range()))
            }) && crate::panicking_extraction::directly_checked(sema, &method) == Some(true)
        });
    Ok(Answer::Holds(found))
}

fn formatted(
    sema: &Sema<'_>,
    call: &ast::MacroCall,
    source: &SourceFile,
    site: Span,
) -> Option<bool> {
    let item = crate::macro_operand::builtin_macro(sema, call)?;
    if !matches!(
        item.name(sema.db).as_str(),
        "println" | "print" | "eprintln" | "eprint" | "format"
    ) {
        return None;
    }
    let block = call.syntax().ancestors().find_map(ast::BlockExpr::cast)?;
    let branch = block.syntax().parent().and_then(ast::IfExpr::cast)?;
    let condition = branch.condition()?;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Unknown conditions provide no unwrap guard"
    )]
    let test = match condition {
        ast::Expr::MethodCallExpr(test) if branch.then_branch()? == block => test,
        ast::Expr::BinExpr(or) if branch.then_branch()? != block => {
            let ast::Expr::MethodCallExpr(test) = or.lhs()? else {
                return None;
            };
            test
        },
        _ => return None,
    };
    let local = extraction::local(sema, test.receiver()?)?;
    let owner = extraction::container(sema, &test)?;
    if local.is_mut(sema.db) {
        return None;
    }
    crate::macro_operand::written_operand(sema, source, site, |expr| {
        let ast::Expr::MethodCallExpr(method) = expr else {
            return None;
        };
        Some(
            extraction::container(sema, &method)? == owner
                && extraction::local(sema, method.receiver()?)? == local,
        )
    })
}

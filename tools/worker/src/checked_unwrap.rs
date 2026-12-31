//! Confirm the identity of a guarded place or a local macro expansion.
use crate::extraction::{self, Sema};
use ra_ap_syntax::{AstNode, SourceFile, TextRange, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

#[derive(Clone, Copy, PartialEq, Eq)]
enum FormattedUnwrap {
    Checked { safe: bool },
    Unrelated,
}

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
            formatted(sema, &call, source, site, false)
                == Some(FormattedUnwrap::Checked { safe: true }),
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
    direct_only: bool,
) -> Option<FormattedUnwrap> {
    let Some(item) = crate::macro_operand::builtin_macro(sema, call) else {
        return Some(FormattedUnwrap::Unrelated);
    };
    if !matches!(
        item.name(sema.db).as_str(),
        "println" | "print" | "eprintln" | "eprint" | "format"
    ) {
        return Some(FormattedUnwrap::Unrelated);
    }
    let block = call.syntax().ancestors().find_map(ast::BlockExpr::cast)?;
    let branch = block.syntax().parent().and_then(ast::IfExpr::cast)?;
    let taken = if branch.then_branch()? == block {
        true
    } else if matches!(branch.else_branch(), Some(ast::ElseBranch::Block(other)) if other == block)
    {
        false
    } else {
        return None;
    };
    let condition = extraction::ungroup(branch.condition()?)?;
    let (test, condition_test_true) = match condition {
        ast::Expr::MethodCallExpr(test) => (test, taken),
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Not) => {
            let ast::Expr::MethodCallExpr(test) = extraction::ungroup(prefix.expr()?)? else {
                return None;
            };
            (test, !taken)
        },
        ast::Expr::BinExpr(or)
            if !direct_only
                && !taken
                && or.op_kind() == Some(ast::BinaryOp::LogicOp(ast::LogicOp::Or)) =>
        {
            let ast::Expr::MethodCallExpr(test) = extraction::ungroup(or.lhs()?)? else {
                return None;
            };
            (test, false)
        },
        _ => return None,
    };
    let predicate = test.name_ref()?;
    let Some(owner) = extraction::container(sema, &test) else {
        if direct_only && sema.resolve_method_call(&test).is_none() {
            return None;
        }
        let ty = sema.type_of_expr(&test.receiver()?)?.original;
        return (!ty.contains_unknown()).then_some(FormattedUnwrap::Unrelated);
    };
    let safe_when_true =
        match (owner, predicate.text()) {
            (extraction::Container::Option, "is_some")
            | (extraction::Container::Result, "is_ok") => true,
            (extraction::Container::Option, "is_none")
            | (extraction::Container::Result, "is_err") => false,
            _ => return Some(FormattedUnwrap::Unrelated),
        };
    let Some(local) = extraction::local(sema, test.receiver()?) else {
        return Some(FormattedUnwrap::Unrelated);
    };
    if local.is_mut(sema.db) {
        return Some(FormattedUnwrap::Unrelated);
    }
    let safe = safe_when_true == condition_test_true;
    crate::macro_operand::written_operand(sema, source, site, |expr| {
        let ast::Expr::MethodCallExpr(method) = expr else {
            return Some(FormattedUnwrap::Unrelated);
        };
        if method.name_ref()?.text() != "unwrap" || method.arg_list()?.args().next().is_some() {
            return Some(FormattedUnwrap::Unrelated);
        }
        if extraction::container(sema, &method) != Some(owner)
            || extraction::local(sema, method.receiver()?) != Some(local)
        {
            return Some(FormattedUnwrap::Unrelated);
        }
        Some(FormattedUnwrap::Checked { safe })
    })
}

pub(crate) fn panicking_in_macro(
    sema: &Sema<'_>,
    source: &SourceFile,
    query: Span,
    site: Span,
) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MacroCall>(source, query).ok_or(Reason::NoNode)?;
    if sema.resolve_macro_call(&call).is_none() {
        return Err(Reason::Unresolved);
    }
    if crate::macro_operand::builtin_macro(sema, &call).is_none() {
        return Ok(Answer::Holds(false));
    }
    let answer = formatted(sema, &call, source, site, true).ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(
        answer == FormattedUnwrap::Checked { safe: false },
    ))
}

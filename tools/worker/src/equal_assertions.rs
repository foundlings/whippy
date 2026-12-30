//! Compare the two borrowed operands selected by the core assertion expansion.
use crate::extraction::Sema;
use ra_ap_hir::{PathResolution, SemanticsScope};
use ra_ap_syntax::{
    AstNode, Edition,
    ast::{self, HasArgList},
};
use whippy_evidence::{Answer, Reason, Span};

fn operands(sema: &Sema<'_>, call: &ast::MacroCall, name: &str) -> Option<(ast::Expr, ast::Expr)> {
    let expansion = sema.expand_macro_call(call)?.value;
    if let Some(inner) = name.strip_prefix("debug_") {
        let nested = expansion
            .descendants()
            .filter_map(ast::MacroCall::cast)
            .find(|c| crate::assertion_division::core_macro(sema, c, inner) == Some(true))?;
        return operands(sema, &nested, inner);
    }
    let matched = expansion.descendants().find_map(ast::MatchExpr::cast)?;
    let ast::Expr::TupleExpr(pair) = matched.expr()? else {
        return None;
    };
    let mut parts = pair.fields();
    let ast::Expr::RefExpr(lhs) = parts.next()? else {
        return None;
    };
    let ast::Expr::RefExpr(rhs) = parts.next()? else {
        return None;
    };
    Some((lhs.expr()?, rhs.expr()?))
}

// A later macro_rules declaration can hide a prelude expansion in the IDE.
// Only recover local primitive values and their integer arithmetic.
fn binding<'db>(scope: &SemanticsScope<'db>, path: &ast::Path) -> Option<ra_ap_hir::Local<'db>> {
    if let Some(PathResolution::Local(local)) = scope.speculative_resolve(path) {
        return Some(local);
    }
    // Parsed fragments lack the hygiene context of a template's local.
    // Only use a unique visible local for a bare identifier.
    if path.qualifier().is_some() || path.coloncolon_token().is_some() {
        return None;
    }
    let name = path.segment()?.name_ref()?;
    let mut locals = Vec::new();
    scope.process_all_names(&mut |key, def| {
        if key.as_str() == name.text()
            && let ra_ap_hir::ScopeDef::Local(local) = def
        {
            locals.push(local);
        }
    });
    let [local] = locals.as_slice() else {
        return None;
    };
    Some(*local)
}

fn local(scope: &SemanticsScope<'_>, lhs: ast::Expr, rhs: ast::Expr, budget: u8) -> Option<bool> {
    let next = budget.checked_sub(1)?;
    match (lhs, rhs) {
        (ast::Expr::PathExpr(a), ast::Expr::PathExpr(b)) => {
            let left = binding(scope, &a.path()?)?;
            let right = binding(scope, &b.path()?)?;
            Some(left == right && left.ty(scope.db).is_int_or_uint())
        },
        (ast::Expr::Literal(a), ast::Expr::Literal(b)) => Some(
            matches!(a.kind(), ast::LiteralKind::IntNumber(_))
                && a.syntax().text() == b.syntax().text(),
        ),
        (ast::Expr::BinExpr(a), ast::Expr::BinExpr(b)) => Some(
            matches!(a.op_kind(), Some(ast::BinaryOp::ArithOp(_)))
                && a.op_kind() == b.op_kind()
                && local(scope, a.lhs()?, b.lhs()?, next)?
                && local(scope, a.rhs()?, b.rhs()?, next)?,
        ),
        _ => Some(false),
    }
}

fn before_shadow(sema: &Sema<'_>, call: &ast::MacroCall) -> Option<bool> {
    let parsed = ast::Expr::parse(&format!("f{}", call.token_tree()?), Edition::CURRENT);
    if !parsed.errors().is_empty() {
        return None;
    }
    let ast::Expr::CallExpr(expr) = parsed.tree() else {
        return None;
    };
    let list = expr.arg_list()?;
    let mut args = list.args();
    local(&sema.scope(call.syntax())?, args.next()?, args.next()?, 8)
}

fn equal(
    sema: &Sema<'_>,
    call: &ast::MacroCall,
    invocation: &ast::MacroCall,
) -> Result<bool, Reason> {
    let Some(label) = call.path().and_then(|p| p.segment()?.name_ref()) else {
        return Ok(false);
    };
    let name = label.text();
    if !matches!(
        name,
        "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne"
    ) {
        return Ok(false);
    }
    let resolved = sema.resolve_macro_call(call).ok_or(Reason::Unresolved)?;
    // A template inherits textual macro scope at its invocation. Keep
    // qualified names bound to the expansion's own resolution.
    let scope = if call
        .path()
        .is_some_and(|path| path.qualifier().is_none() && path.coloncolon_token().is_none())
    {
        invocation
    } else {
        call
    };
    let visible = crate::macro_scope::visible(sema, scope, resolved).ok_or(Reason::Unresolved)?;
    if !visible.module(sema.db).krate(sema.db).is_builtin(sema.db)
        || visible.name(sema.db).as_str() != name
    {
        return Ok(false);
    }
    if visible != resolved {
        return before_shadow(sema, call).ok_or(Reason::Unresolved);
    }
    let (lhs, rhs) = operands(sema, call, name).ok_or(Reason::NoNode)?;
    crate::equal_operands::equivalent(sema, lhs, rhs, &mut 128)
}

pub fn of(sema: &Sema<'_>, call: &ast::MacroCall) -> Result<Answer, Reason> {
    let mut sites = Vec::new();
    let mut record = |token: ra_ap_syntax::SyntaxToken| {
        let range = token.text_range();
        sites.push(Span {
            start: range.start().into(),
            end: range.end().into(),
        });
    };
    if call
        .syntax()
        .ancestors()
        .filter_map(ast::Fn::cast)
        .filter_map(|f| sema.to_fn_def(&f))
        .any(|f| f.is_test(sema.db))
    {
        return Ok(Answer::Spans(sites));
    }
    let file = sema.original_range(call.syntax()).file_id.file_id(sema.db);
    if equal(sema, call, call)? {
        record(call.excl_token().ok_or(Reason::NoNode)?);
    } else if let Some(item) = sema.resolve_macro_call(call)
        && let Some(def) = crate::macro_scope::local(sema, item, file)
    {
        let tree = def.token_tree().ok_or(Reason::NoNode)?;
        let expansion = sema.expand_macro_call(call).ok_or(Reason::Unresolved)?;
        for nested in expansion
            .value
            .descendants()
            .filter_map(ast::MacroCall::cast)
        {
            if let Some(token) = nested
                .excl_token()
                .and_then(|t| crate::template::mapped(sema, file, &tree, &t))
                && equal(sema, &nested, call)?
            {
                record(token)
            }
        }
    }
    Ok(Answer::Spans(sites))
}

use crate::definition;
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn ignored(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<Span> {
    let mut args = call.arg_list()?.args();
    let ast::Expr::ClosureExpr(closure) = args.next()? else {
        return None;
    };
    let mut params = closure.param_list()?.params();
    if args.next().is_some()
        || !matches!(params.next()?.pat()?, ast::Pat::WildcardPat(_))
        || params.next().is_some()
    {
        return None;
    }
    let Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        name,
    } = definition::method(sema, call)?
    else {
        return None;
    };
    if path != "result::Result" || name != "map_err" {
        return None;
    }
    let range = sema.original_range(closure.syntax()).range;
    Some(Span {
        start: range.start().into(),
        end: range.end().into(),
    })
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    if let Some(call) = crate::answer::node::<ast::MethodCallExpr>(source, span) {
        return Ok(Answer::Spans(ignored(sema, &call).into_iter().collect()));
    }
    let print = crate::answer::node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let item = sema.resolve_macro_call(&print).ok_or(Reason::Unresolved)?;
    if definition::origin(sema.db, item.module(sema.db).krate(sema.db)) != Origin::Builtin
        || item.name(sema.db).as_str() != "println"
    {
        return Ok(Answer::Spans(Vec::new()));
    }
    let tree = print.token_tree().ok_or(Reason::NoNode)?;
    let mut spans = Vec::new();
    for token in tree
        .syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| token.text() == "map_err")
    {
        for target in sema.descend_into_macros(token) {
            if let Some(call) = target
                .parent()
                .and_then(ast::NameRef::cast)
                .and_then(|name| name.syntax().parent())
                .and_then(ast::MethodCallExpr::cast)
                && let Some(site) = ignored(sema, &call)
                && !spans.contains(&site)
            {
                spans.push(site);
            }
        }
    }
    Ok(Answer::Spans(spans))
}

//! Written enumerate adapters immediately unpacked into an unused index and an item.
use crate::{
    answer::node,
    iterator_maps::{
        Container, Sema, argument, bare, canonical_type, local_of, method_owner, one_parameter,
        resolved_type,
    },
};
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{HasArgList, HasLoopBody, HasName},
};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let (receiver, pat, body) = if let Some(loop_) = node::<ast::ForExpr>(source, span) {
        (
            loop_.iterable(),
            loop_.pat(),
            loop_.loop_body().map(ast::Expr::BlockExpr),
        )
    } else {
        let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
        if method_owner(sema, &call)? != Some(Container::Iterator) {
            return Ok(Answer::Holds(false));
        }
        let ast::Expr::ClosureExpr(closure) = argument(&call)? else {
            return Ok(Answer::Holds(false));
        };
        (
            call.receiver(),
            one_parameter(&closure)?.pat(),
            closure.body(),
        )
    };
    let receiver = bare(receiver.ok_or(Reason::NoNode)?)?;
    let ast::Pat::TuplePat(tuple) = pat.ok_or(Reason::NoNode)? else {
        return Ok(Answer::Holds(false));
    };
    let mut fields = tuple.fields();
    let index = fields.next().ok_or(Reason::NoNode)?;
    let item = fields.next().ok_or(Reason::NoNode)?;
    if fields.next().is_some() || matches!(item, ast::Pat::RestPat(_)) {
        return Ok(Answer::Holds(false));
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only wildcards and unused underscore bindings discard the index"
    )]
    match index {
        ast::Pat::WildcardPat(_) => {},
        ast::Pat::IdentPat(binding) if binding.pat().is_none() => {
            let name = binding.name().ok_or(Reason::NoNode)?;
            if !name.text().starts_with('_') {
                return Ok(Answer::Holds(false));
            }
            let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
            let body = body.ok_or(Reason::NoNode)?;
            // Names inside unexpanded tokens might be uses, including format captures.
            for path in body.syntax().descendants().filter_map(ast::PathExpr::cast) {
                if path
                    .path()
                    .and_then(|path| path.as_single_name_ref())
                    .is_some_and(|path| path.text() == name.text())
                    && local_of(sema, &ast::Expr::PathExpr(path))? == Some(local)
                {
                    return Ok(Answer::Holds(false));
                }
            }
            if body
                .syntax()
                .descendants()
                .filter_map(ast::MacroCall::cast)
                .any(|macro_| macro_.syntax().text().to_string().contains(&*name.text()))
            {
                return Ok(Answer::Holds(false));
            }
        },
        _ => return Ok(Answer::Holds(false)),
    }
    if !canonical_type(
        sema,
        &resolved_type(sema, &receiver)?,
        "iter::adapters::enumerate::Enumerate",
    ) {
        return Ok(Answer::Holds(false));
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only a local path can require initializer lookup"
    )]
    let initialized = match &receiver {
        ast::Expr::PathExpr(_) => {
            let Some(local) = local_of(sema, &receiver)? else {
                return Ok(Answer::Holds(false));
            };
            if local.is_mut(sema.db) {
                return Ok(Answer::Holds(false));
            }
            let local_source = local.primary_source(sema.db);
            let binding = local_source.as_ident_pat().ok_or(Reason::NoNode)?;
            let Some(statement) = binding.syntax().parent().and_then(ast::LetStmt::cast) else {
                return Ok(Answer::Holds(false));
            };
            if statement.syntax().ancestors().last().as_ref() != Some(source.syntax()) {
                return Ok(Answer::Holds(false));
            }
            bare(statement.initializer().ok_or(Reason::NoNode)?)?
        },
        _ => receiver,
    };
    let ast::Expr::MethodCallExpr(enumerate) = initialized else {
        return Ok(Answer::Holds(false));
    };
    let dot = enumerate.dot_token().ok_or(Reason::NoNode)?;
    let name = enumerate.name_ref().ok_or(Reason::NoNode)?;
    if name.text() != "enumerate"
        || dot.text_range().end() != name.syntax().text_range().start()
        || !enumerate
            .arg_list()
            .is_some_and(|list| list.args().next().is_none())
        || method_owner(sema, &enumerate)? != Some(Container::Iterator)
    {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Spans(vec![Span {
        start: dot.text_range().start().into(),
        end: enumerate.syntax().text_range().end().into(),
    }]))
}

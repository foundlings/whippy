//! Resolve a local declarative identity macro around the standard NonNull conversion.
use crate::{answer::node, macro_scope};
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

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    let origin = sema.original_range(call.syntax()).file_id;
    if item.kind(sema.db) != MacroKind::Declarative
        || macro_scope::local(sema, item, origin.file_id(sema.db)).is_none()
    {
        return Ok(Answer::Listed(None));
    }
    let input = call.token_tree().ok_or(Reason::NoNode)?;
    let mut tokens = input.syntax().descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia());
    tokens.next().ok_or(Reason::NoNode)?;
    let mut contents = tokens.collect::<Vec<_>>();
    contents.pop().ok_or(Reason::NoNode)?;
    let input_range = ra_ap_syntax::TextRange::new(
        contents.first().ok_or(Reason::NoNode)?.text_range().start(),
        contents.last().ok_or(Reason::NoNode)?.text_range().end(),
    );
    let expansion = sema.expand_macro_call(&call).ok_or(Reason::Unresolved)?.value;
    for outer in expansion.descendants().filter_map(ast::CallExpr::cast) {
        if !standard_call(sema, &outer, "ptr::non_null::NonNull", "new_unchecked") { continue; }
        let Some(outer_arg) = outer.arg_list().and_then(|list| {
            let mut args = list.args(); let first = args.next()?; (args.next().is_none()).then_some(first)
        }) else { continue };
        let Some(inner) = ast::CallExpr::cast(outer_arg.syntax().clone()) else { continue };
        if !standard_call(sema, &inner, "boxed::Box", "into_raw") { continue; }
        let Some(argument) = inner.arg_list().and_then(|list| {
            let mut args = list.args(); let first = args.next()?; (args.next().is_none()).then_some(first)
        }) else { continue };
        let Some(mapped) = sema.original_range_opt(argument.syntax())
            .filter(|range| range.file_id == origin && input_range.contains_range(range.range)) else { continue; };
        let snippet = source.syntax().text().slice(mapped.range).to_string();
        return Ok(Answer::Listed(Some(format!("Box::into_non_null({snippet})"))));
    }
    Ok(Answer::Listed(None))
}

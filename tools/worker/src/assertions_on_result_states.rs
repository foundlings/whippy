//! Resolve assertions on the variant of the standard `Result` type.
use ra_ap_hir::{LangItem, Local, PathResolution, Trait};
use ra_ap_ide_db::{defs::Definition as IdeDefinition, search::SearchScope};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

use crate::extraction::Sema;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let Some(token) = crate::assertion_condition::method(sema, &call)? else {
        return Ok(Answer::Holds(false));
    };
    let method = sema.descend_into_macros(token).into_iter().find_map(|expanded| {
        let name = expanded.text();
        if !matches!(name, "is_ok" | "is_err") {
            return None;
        }
        let method = expanded
            .parent()
            .and_then(|name| name.parent())
            .and_then(ast::MethodCallExpr::cast)?;
        let Definition::Method {
            owner: Owner::Inherent {
                origin: Origin::Builtin,
                path,
            },
            name: resolved,
        } = crate::definition::method(sema, &method)?
        else {
            return None;
        };
        (path == "result::Result" && resolved == name).then_some((method, name))
    });
    let Some((method, name)) = method else {
        return Ok(Answer::Holds(false));
    };
    let receiver = method.receiver().ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
    let result = info.original.strip_references();
    if !crate::extraction::typed_container(sema, &result)
        .is_some_and(|container| container == crate::extraction::Container::Result)
    {
        return Ok(Answer::Holds(false));
    }
    let mut arguments = result.type_arguments();
    let value = arguments.next().ok_or(Reason::UnknownType)?;
    let error = arguments.next().ok_or(Reason::UnknownType)?;
    let discarded = if name == "is_ok" { error } else { value };
    if discarded.is_unit() || discarded.is_never() || discarded.contains_unknown() {
        return Ok(Answer::Holds(false));
    }
    let scope = sema.scope(method.syntax()).ok_or(Reason::Unresolved)?;
    let debug = Trait::lang(sema.db, scope.krate(), LangItem::Debug).ok_or(Reason::Unresolved)?;
    if !discarded.impls_trait(sema.db, debug, &[]) {
        return Ok(Answer::Holds(false));
    }
    let copy = Trait::lang(sema.db, scope.krate(), LangItem::Copy).ok_or(Reason::Unresolved)?;
    if info.original.is_reference() {
        if !result.impls_trait(sema.db, copy, &[]) {
            return Ok(Answer::Holds(false));
        }
    } else if !result.impls_trait(sema.db, copy, &[]) {
        let Some(ast::Expr::PathExpr(path) = crate::extraction::ungroup(receiver.clone()) else {
            return Ok(Answer::Holds(true));
        };
        let Some(PathResolution::Local(local)) = path.path().and_then(|path| sema.resolve_path(&path)) else {
            return Ok(Answer::Holds(true));
        };
        if used_after(sema, local, &call) {
            return Ok(Answer::Holds(false));
        }
    }
    Ok(Answer::Holds(true))
}

fn used_after(sema: &Sema<'_>, local: Local<'_>, call: &ast::MacroCall) -> bool {
    let end = call
        .syntax()
        .ancestors()
        .find(|node| ast::Fn::can_cast(node.kind()) || ast::ClosureExpr::can_cast(node.kind()))
        .map_or(call.syntax().text_range().end(), |owner| {
            sema.original_range(&owner).range.end()
        });
    let start = sema.original_range(call.syntax()).range.end();
    if end <= start {
        return false;
    }
    let mut scope = sema.original_range(call.syntax());
    scope.range = ra_ap_syntax::TextRange::new(start, end);
    let mut found = false;
    IdeDefinition::Local(local)
        .usages(sema)
        .in_scope(&SearchScope::file_range(scope))
        .search(&mut |_, _| {
            found = true;
            true
        });
    found
}

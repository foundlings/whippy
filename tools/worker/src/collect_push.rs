//! Semantic guards for adjacent collection pushes before iteration.
use ra_ap_syntax::ast::HasName;
use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let statement = crate::answer::node::<ast::LetStmt>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Pat::IdentPat(binding)) = statement.pat() else {
        return Ok(Answer::Holds(false));
    };
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let Some(initializer) = statement.initializer() else {
        return Ok(Answer::Holds(false));
    };
    let ast::Expr::MethodCallExpr(collect) = initializer else {
        return Ok(Answer::Holds(false));
    };
    if !collect
        .name_ref()
        .is_some_and(|name| name.text() == "collect")
        || crate::iterator_maps::method_owner(sema, &collect)?
            != Some(crate::iterator_maps::Container::Iterator)
    {
        return Ok(Answer::Holds(false));
    }
    let collected = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(collect.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    let standard = collected
        .as_adt()
        .and_then(|adt| crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)));
    if !standard.is_some_and(|path| {
        matches!(
            path.as_str(),
            "vec::Vec"
                | "collections::vec_deque::VecDeque"
                | "collections::linked_list::LinkedList"
        )
    }) {
        return Ok(Answer::Holds(false));
    }
    let Some(block) = statement
        .syntax()
        .ancestors()
        .find_map(ast::BlockExpr::cast)
    else {
        return Ok(Answer::Holds(false));
    };
    let name = binding.name().ok_or(Reason::NoNode)?;
    if block.syntax().descendants().any(|node| {
        ast::MacroCall::can_cast(node.kind()) && node.text().to_string().contains(name.text())
    }) {
        return Ok(Answer::Holds(false));
    }
    let paths = block.syntax().descendants().filter_map(ast::PathExpr::cast).filter_map(|path| path.path().map(|written| (path, written))).filter(|(_, written)| matches!(sema.resolve_path(written), Some(PathResolution::Local(found)) if found == local)).collect::<Vec<_>>();
    if paths.len() < 2 {
        return Ok(Answer::Holds(false));
    }
    let mut mutations = 0usize;
    let mut final_iteration = false;
    for (path, _) in paths {
        let Some(parent) = path.syntax().parent() else {
            return Err(Reason::NoNode);
        };
        if let Some(call) = ast::MethodCallExpr::cast(parent) {
            let method = call.name_ref().ok_or(Reason::NoNode)?.text().to_string();
            if matches!(
                method.as_str(),
                "push" | "push_back" | "push_front" | "extend"
            ) {
                if !sema.resolve_method_call(&call).is_some_and(|resolved| {
                    resolved.module(sema.db).krate(sema.db).is_builtin(sema.db)
                }) {
                    return Ok(Answer::Holds(false));
                }
                mutations = mutations.checked_add(1).ok_or(Reason::UnknownType)?;
            } else if method == "into_iter"
                && call
                    .receiver()
                    .is_some_and(|receiver| receiver.syntax() == path.syntax())
            {
                if !sema.resolve_method_call(&call).is_some_and(|resolved| {
                    resolved.module(sema.db).krate(sema.db).is_builtin(sema.db)
                }) {
                    return Ok(Answer::Holds(false));
                }
                final_iteration = true;
            } else {
                return Ok(Answer::Holds(false));
            }
        } else {
            return Ok(Answer::Holds(false));
        }
    }
    let iterator = collect.receiver().ok_or(Reason::NoNode)?;
    let ast::Expr::PathExpr(path_expression) = iterator else {
        return Ok(Answer::Holds(false));
    };
    let Some(path) = path_expression.path() else {
        return Ok(Answer::Holds(false));
    };
    let Some(PathResolution::Local(parameter)) = sema.resolve_path(&path) else {
        return Ok(Answer::Holds(false));
    };
    if !parameter.is_param(sema.db) {
        return Ok(Answer::Holds(false));
    }
    let iterator_type = parameter.ty(sema.db);
    if iterator_type.iterator_item(sema.db).is_none() {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(mutations > 0 && final_iteration))
}

//! Trace simple locals by definition, including shadowing and macro uses.
use crate::{answer::node, extraction::Sema};
use ra_ap_ide_db::{
    defs::Definition,
    search::{FileReferenceNode, SearchScope},
};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

fn ordinary_use(sema: &Sema<'_>, path: ast::PathExpr) -> bool {
    let Some(parent) = path.syntax().parent() else {
        return false;
    };
    if let Some(method) = ast::MethodCallExpr::cast(parent.clone()) {
        if !method
            .receiver()
            .is_some_and(|recv| recv.syntax() == path.syntax())
        {
            return false;
        }
        return method
            .name_ref()
            .is_some_and(|name| name.text() != "by_ref")
            && matches!(
                crate::iterator_maps::method_owner(sema, &method),
                Ok(Some(crate::iterator_maps::Container::Iterator))
            );
    }
    if let Some(reference) = ast::RefExpr::cast(parent.clone()) {
        return reference.mut_token().is_none();
    }
    if let Some(for_expr) = ast::ForExpr::cast(parent) {
        return for_expr
            .iterable()
            .is_some_and(|it| it.syntax() == path.syntax());
    }
    false
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let stmt = node::<ast::LetStmt>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Pat::IdentPat(binding)) = stmt.pat() else {
        return Ok(Answer::Holds(false));
    };
    let init = stmt.initializer().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&init)
        .ok_or(Reason::UnknownType)?
        .original;
    if (ty.is_reference() && !ty.is_mutable_reference())
        || !crate::iterator_maps::canonical_type(
            sema,
            &ty.strip_references(),
            "iter::adapters::peekable::Peekable",
        )
    {
        return Ok(Answer::Holds(false));
    }
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let scope = SearchScope::single_file(sema.original_range(stmt.syntax()).file_id);
    let mut escapes = false;
    Definition::Local(local)
        .usages(sema)
        .in_scope(&scope)
        .search(&mut |_, reference| {
            escapes = match reference.name {
                FileReferenceNode::NameRef(name) => !name
                    .syntax()
                    .ancestors()
                    .find_map(ast::PathExpr::cast)
                    .is_some_and(|p| ordinary_use(sema, p)),
                _ => true,
            };
            escapes
        });
    Ok(Answer::Holds(!escapes))
}

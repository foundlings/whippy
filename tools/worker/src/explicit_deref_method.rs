use crate::{answer::node, definition, extraction::Sema};
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    if expression.syntax().ancestors().filter_map(ast::Impl::cast).any(|implementation| {
        implementation
            .trait_()
            .and_then(|trait_| trait_.path())
            .and_then(|path| sema.resolve_path(&path))
            .is_some_and(|resolution| matches!(resolution,
                ra_ap_hir::PathResolution::Def(ModuleDef::Trait(trait_))
                    if trait_.module(sema.db).krate(sema.db).is_builtin(sema.db)
                        && ModuleDef::Trait(trait_)
                            .canonical_path(sema.db, trait_.module(sema.db).krate(sema.db).edition(sema.db))
                            .is_some_and(|path| matches!(path.as_str(), "ops::deref::Deref" | "ops::deref::DerefMut"))))
    }) {
        return Ok(Answer::Holds(false));
    }
    let function = if let Some(call) = node::<ast::MethodCallExpr>(source, span) {
        sema.resolve_method_call(&call)
    } else if let Some(call) = node::<ast::CallExpr>(source, span) {
        match definition::call(sema, &call) {
            Some(whippy_evidence::Definition::Method { .. }) => {
                let ast::Expr::PathExpr(path) = call.expr().ok_or(Reason::NoNode)? else {
                    return Ok(Answer::Holds(false));
                };
                match sema.resolve_path(&path.path().ok_or(Reason::NoNode)?) {
                    Some(ra_ap_hir::PathResolution::Def(ModuleDef::Function(function))) => Some(function),
                    Some(_) => None,
                    None => return Err(Reason::Unresolved),
                }
            },
            Some(_) => None,
            None => return Err(Reason::Unresolved),
        }
    } else {
        return Err(Reason::NoNode);
    };
    let holds = function.is_some_and(|function| {
        matches!(function.name(sema.db).as_str(), "deref" | "deref_mut")
            && (definition::builtin_trait_method(sema.db, function, "ops::deref::Deref")
                || definition::builtin_trait_method(sema.db, function, "ops::deref::DerefMut"))
    });
    Ok(Answer::Holds(holds))
}

//! Check every resolved reference before suggesting a different local type.
use crate::answer::node;
use ra_ap_hir::{BuiltinType, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::{
    RootDatabase,
    defs::Definition,
    search::{FileReferenceNode, SearchScope},
};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasGenericParams};
use whippy_evidence::{Answer, Reason, Span, Type};

type Sema<'a> = Semantics<'a, RootDatabase>;

fn concrete_call(sema: &Sema<'_>, call: &ast::CallExpr) -> Option<bool> {
    let ast::Expr::PathExpr(expr) = call.expr()? else {
        return Some(false);
    };
    let PathResolution::Def(ModuleDef::Function(function)) = sema.resolve_path(&expr.path()?)?
    else {
        return Some(false);
    };
    let decl = sema.source(function)?.value;
    Some(decl.generic_param_list().is_none() && decl.where_clause().is_none())
}

fn target(sema: &Sema<'_>, name: &ast::NameRef) -> Option<BuiltinType> {
    let path = name.syntax().ancestors().find_map(ast::PathExpr::cast)?;
    let cast = path.syntax().parent().and_then(ast::CastExpr::cast)?;
    if cast.expr()? != ast::Expr::PathExpr(path) {
        return None;
    }
    for parent in cast.syntax().ancestors().skip(1) {
        match ast::Expr::cast(parent.clone()) {
            Some(ast::Expr::ClosureExpr(_)) => break,
            Some(ast::Expr::CallExpr(call)) if !concrete_call(sema, &call)? => return None,
            Some(ast::Expr::MethodCallExpr(call)) => {
                let method = sema.resolve_method_call(&call)?;
                if sema.source(method)?.value.generic_param_list().is_some() {
                    return None;
                }
            },
            _ if ast::Stmt::can_cast(parent.kind()) => break,
            _ => {},
        }
    }
    let written = cast.ty()?;
    let ty = sema
        .type_of_expr(&ast::Expr::CastExpr(cast))?
        .original
        .as_builtin()?;
    ((ty.is_int() || ty.is_uint()) && written.syntax().text() == ty.name().as_str()).then_some(ty)
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let stmt = node::<ast::LetStmt>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Pat::IdentPat(binding)) = stmt.pat() else {
        return Err(Reason::NoNode);
    };
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let scope = SearchScope::single_file(sema.original_range(stmt.syntax()).file_id);
    let mut common = None;
    let mut incompatible = false;
    Definition::Local(local)
        .usages(sema)
        .in_scope(&scope)
        .search(&mut |_, reference| {
            let next = match reference.name {
                FileReferenceNode::NameRef(name)
                    if name.syntax().ancestors().last().as_ref() == Some(source.syntax()) =>
                {
                    target(sema, &name)
                },
                _ => None,
            };
            incompatible = next.is_none() || common.is_some() && next != common;
            common = next;
            incompatible
        });
    match common {
        Some(ty) if !incompatible => Ok(Answer::Type(Type::Integer(ty.name().as_str().to_owned()))),
        _ => Ok(Answer::Holds(false)),
    }
}

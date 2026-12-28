//! Whether a written vector literal is small and only used through slice operations.
use ra_ap_hir::{Semantics, Type};
use ra_ap_ide_db::{
    RootDatabase,
    defs::Definition,
    search::{FileReferenceNode, SearchScope},
};
use ra_ap_syntax::{AstNode, SourceFile, SyntaxNode, ast, ast::HasArgList};
use whippy_evidence::{Answer, Constant, Reason, Span};

use crate::vector::{self, VectorArguments};
type Sema<'a> = Semantics<'a, RootDatabase>;

fn slice_reference(ty: &Type<'_>) -> bool {
    ty.as_reference().is_some_and(|(inner, _)| inner.is_slice())
}

fn for_iterable(parent: &SyntaxNode, expr: &ast::Expr) -> bool {
    ast::ForExpr::cast(parent.clone())
        .and_then(|loop_expr| loop_expr.iterable())
        .is_some_and(|iterable| iterable == *expr)
}

fn slice_use(sema: &Sema<'_>, expr: &ast::Expr) -> bool {
    sema.type_of_expr(expr)
        .is_some_and(|info| slice_reference(&info.adjusted()))
        || expr.syntax().parent().is_some_and(|parent| {
            ast::IndexExpr::cast(parent.clone())
                .and_then(|index| index.base())
                .is_some_and(|base| base == *expr)
        })
}

fn local_uses(sema: &Sema<'_>, statement: &ast::LetStmt, borrowed: bool) -> bool {
    let Some(ast::Pat::IdentPat(binding)) = statement.pat() else {
        return false;
    };
    let Some(local) = sema.to_def(&binding) else {
        return false;
    };
    let scope = SearchScope::single_file(sema.original_range(statement.syntax()).file_id);
    let mut incompatible = false;
    Definition::Local(local)
        .usages(sema)
        .in_scope(&scope)
        .search(&mut |_, reference| {
            let inspected = if let FileReferenceNode::NameRef(name) = reference.name {
                name.syntax()
                    .ancestors()
                    .find_map(ast::PathExpr::cast)
                    .is_some_and(|path| {
                        let expr = ast::Expr::PathExpr(path);
                        slice_use(sema, &expr)
                            || expr
                                .syntax()
                                .parent()
                                .and_then(ast::MethodCallExpr::cast)
                                .is_some_and(|call| {
                                    call.receiver().as_ref() == Some(&expr)
                                        && call
                                            .arg_list()
                                            .is_some_and(|args| args.args().next().is_none())
                                        && call.name_ref().is_some_and(|name| {
                                            matches!(name.text(), "as_ptr" | "is_empty" | "len")
                                        })
                                })
                    })
            } else {
                false
            };
            incompatible = !inspected;
            incompatible
        });
    // A borrowed local may be returned or coerced at its only use. A written
    // annotation on an owned local would continue to require a vector.
    !incompatible && (borrowed || statement.ty().is_none())
}

fn compatible_use(sema: &Sema<'_>, expr: ast::Expr) -> bool {
    let mut outer = expr;
    while let Some(paren) = outer.syntax().parent().and_then(ast::ParenExpr::cast) {
        outer = ast::Expr::ParenExpr(paren);
    }
    let mut borrowed = false;
    if let Some(reference) = outer.syntax().parent().and_then(ast::RefExpr::cast) {
        borrowed = true;
        outer = ast::Expr::RefExpr(reference);
        while let Some(paren) = outer.syntax().parent().and_then(ast::ParenExpr::cast) {
            outer = ast::Expr::ParenExpr(paren);
        }
    }
    let Some(parent) = outer.syntax().parent() else {
        return false;
    };
    if let Some(statement) = ast::LetStmt::cast(parent.clone()) {
        if statement.ty().is_some() {
            return borrowed && slice_use(sema, &outer);
        }
        return local_uses(sema, &statement, borrowed);
    }
    for_iterable(&parent, &outer) || slice_use(sema, &outer)
}

fn within_stack_limit(sema: &Sema<'_>, args: VectorArguments) -> Result<bool, Reason> {
    let (value, length) = match args {
        VectorArguments::Empty => return Ok(true),
        VectorArguments::Repeat { value, length } => {
            let info = sema.type_of_expr(&value).ok_or(Reason::UnknownType)?;
            if !info.original.is_copy(sema.db) {
                return Ok(false);
            }
            let Constant::Integer(length) = crate::constant::direct(sema, &length)? else {
                return Ok(false);
            };
            let Ok(length) = u64::try_from(length) else {
                return Ok(false);
            };
            (value, length)
        },
        VectorArguments::Elements(array) => {
            let ast::ArrayExprKind::ElementList(mut values) = array.kind() else {
                return Ok(false);
            };
            let Some(value) = values.next() else {
                return Ok(true);
            };
            let length =
                u64::try_from(values.count()).map_err(|_overflow| Reason::UnknownLayout)?;
            (value, length.saturating_add(1))
        },
    };
    let ty = sema
        .type_of_expr(&value)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    let layout = ty
        .layout(sema.db)
        .map_err(|_unknown| Reason::UnknownLayout)?;
    Ok(layout
        .size()
        .checked_mul(length)
        .is_some_and(|bytes| bytes <= 200))
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let expr = call
        .syntax()
        .parent()
        .and_then(ast::MacroExpr::cast)
        .ok_or(Reason::NoNode)?;
    if !vector::builtin_macro(sema, &call) || !compatible_use(sema, ast::Expr::MacroExpr(expr)) {
        return Ok(Answer::Holds(false));
    }
    let Some(args) = vector::arguments(sema, &call)? else {
        return Ok(Answer::Holds(false));
    };
    within_stack_limit(sema, args).map(Answer::Holds)
}

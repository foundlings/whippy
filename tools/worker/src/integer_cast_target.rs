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
    let initializer = stmt.initializer().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&initializer)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() || ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    if !ty
        .as_builtin()
        .is_some_and(|builtin| builtin.is_int() || builtin.is_uint())
        || ty != local.ty(sema.db)
    {
        return Ok(Answer::Holds(false));
    }
    // The inferred type alone can reflect the binding annotation. Require a
    // concrete return type before suggesting a cast on the initializer.
    if initializer
        .syntax()
        .descendants()
        .any(|node| ast::BlockExpr::cast(node).is_some_and(|block| block.unsafe_token().is_some()))
    {
        return Ok(Answer::Holds(false));
    }
    let function = match &initializer {
        ast::Expr::CallExpr(call) => {
            let callee = call.expr().ok_or(Reason::NoNode)?;
            let callable = sema
                .resolve_expr_as_callable(&callee)
                .ok_or(Reason::Unresolved)?;
            let ra_ap_hir::CallableKind::Function(function) = callable.kind() else {
                return Ok(Answer::Holds(false));
            };
            Some(function)
        },
        ast::Expr::MethodCallExpr(call) => {
            Some(sema.resolve_method_call(call).ok_or(Reason::Unresolved)?)
        },
        _ => None,
    };
    if function.is_some_and(|f| f.ret_type(sema.db).as_builtin() != ty.as_builtin()) {
        return Ok(Answer::Holds(false));
    }
    let scope = SearchScope::single_file(sema.original_range(stmt.syntax()).file_id);
    let mut common = None;
    let mut incompatible = false;
    let mut use_count = 0_usize;
    Definition::Local(local)
        .usages(sema)
        .in_scope(&scope)
        .search(&mut |_, reference| {
            use_count += 1;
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
    let noncoercible_single_use = use_count == 1
        && stmt
            .initializer()
            .is_some_and(|initializer| !coercible_integer(&initializer));
    match common {
        Some(ty) if !incompatible && !noncoercible_single_use => {
            Ok(Answer::Type(Type::Integer(ty.name().as_str().to_owned())))
        },
        _ => Ok(Answer::Holds(false)),
    }
}

fn coercible_integer(expression: &ast::Expr) -> bool {
    match expression {
        ast::Expr::Literal(literal) => matches!(
            literal.kind(),
            ast::LiteralKind::IntNumber(number) if number.suffix().is_none()
        ),
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Neg) => {
            prefix.expr().is_some_and(|inner| coercible_integer(&inner))
        },
        ast::Expr::BinExpr(binary) => {
            binary.lhs().is_some_and(|lhs| coercible_integer(&lhs))
                && binary.rhs().is_some_and(|rhs| coercible_integer(&rhs))
        },
        _ => false,
    }
}

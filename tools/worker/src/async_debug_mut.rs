//! Prove narrow debug and awaited-block uses of mutable references.
use ra_ap_hir::{ModuleDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasVisibility};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let receiver = crate::answer::node::<ast::SelfParam>(source, span);
    let binding = crate::answer::node::<ast::IdentPat>(source, span);
    if receiver.is_none() && binding.is_none() {
        return Err(Reason::NoNode);
    }
    let local = binding
        .as_ref()
        .map(|parameter| sema.to_def(parameter).ok_or(Reason::Unresolved))
        .transpose()?;
    if let Some(local) = &local {
        let ty = local.ty(sema.db);
        let Some(inner) = ty.as_reference_inner() else {
            return Ok(Answer::Holds(false));
        };
        if !ty.is_mutable_reference()
            || !inner
                .as_builtin()
                .is_some_and(|builtin| matches!(builtin.name().as_str(), "i32" | "u32"))
        {
            return Ok(Answer::Holds(false));
        }
    }
    if receiver.as_ref().is_some_and(|parameter| {
        parameter.ty().is_some() || parameter.kind() != ast::SelfParamKind::MutRef
    }) {
        return Ok(Answer::Holds(false));
    }
    let function = receiver
        .as_ref()
        .map(|parameter| parameter.syntax())
        .or_else(|| binding.as_ref().map(|parameter| parameter.syntax()))
        .and_then(|syntax| syntax.ancestors().find_map(ast::Fn::cast))
        .ok_or(Reason::NoNode)?;
    if function.visibility().is_some() || function.unsafe_token().is_some() {
        return Ok(Answer::Holds(false));
    }
    if function
        .param_list()
        .and_then(|parameters| parameters.self_param())
        .is_some()
        && !function
            .syntax()
            .parent()
            .and_then(ast::AssocItemList::cast)
            .and_then(|list| list.syntax().parent())
            .and_then(ast::Impl::cast)
            .is_some_and(|implementation| implementation.trait_().is_none())
    {
        return Ok(Answer::Holds(false));
    }
    let definition = sema.to_def(&function).ok_or(Reason::Unresolved)?;
    if crate::needless_pass_by_ref_mut::function_item_used(
        sema,
        source,
        ModuleDef::Function(definition),
    )? || crate::needless_pass_by_ref_mut::function_used_outside_source(sema, source, definition)
    {
        return Ok(Answer::Holds(false));
    }
    let body = function.body().ok_or(Reason::NoNode)?;
    if receiver.is_some() && function.async_token().is_none() {
        return Ok(Answer::Holds(
            body.tail_expr().is_none()
                && body
                    .stmt_list()
                    .is_none_or(|statements| statements.statements().next().is_none()),
        ));
    }
    if function.async_token().is_none() {
        return Ok(Answer::Holds(false));
    }
    if body.tail_expr().is_some() {
        return Ok(Answer::Holds(false));
    }
    let mut statements = body
        .stmt_list()
        .into_iter()
        .flat_map(|list| list.statements());
    let Some(ast::Stmt::ExprStmt(statement)) = statements.next() else {
        return Ok(Answer::Holds(false));
    };
    if statements.next().is_some() {
        return Ok(Answer::Holds(false));
    }
    if let Some(ast::Expr::MacroExpr(expression)) = statement.expr() {
        let call = expression.macro_call().ok_or(Reason::NoNode)?;
        let resolved = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
        if !resolved.module(sema.db).krate(sema.db).is_builtin(sema.db)
            || resolved.name(sema.db).as_str() != "println"
        {
            return Ok(Answer::Holds(false));
        }
        let Some(tokens) = call.token_tree() else {
            return Ok(Answer::Holds(false));
        };
        let mut parts = tokens
            .syntax()
            .children_with_tokens()
            .filter(|part| !part.kind().is_trivia());
        let direct = parts
            .next()
            .is_some_and(|token| token.kind() == ra_ap_syntax::SyntaxKind::L_PAREN)
            && parts
                .next()
                .is_some_and(|token| token.to_string() == r#""{:?}""#)
            && parts
                .next()
                .is_some_and(|token| token.kind() == ra_ap_syntax::SyntaxKind::COMMA)
            && parts
                .next()
                .is_some_and(|token| token.kind() == ra_ap_syntax::SyntaxKind::IDENT)
            && parts
                .next()
                .is_some_and(|token| token.kind() == ra_ap_syntax::SyntaxKind::R_PAREN)
            && parts.next().is_none();
        return Ok(Answer::Holds(direct));
    }
    let Some(ast::Expr::AwaitExpr(awaited)) = statement.expr() else {
        return Ok(Answer::Holds(false));
    };
    let Some(ast::Expr::BlockExpr(block)) = awaited.expr() else {
        return Ok(Answer::Holds(false));
    };
    if block.async_token().is_none() || block.tail_expr().is_some() {
        return Ok(Answer::Holds(false));
    }
    let inner_statements = block
        .stmt_list()
        .into_iter()
        .flat_map(|list| list.statements());
    let mut mutated = false;
    let mut found_assignment = false;
    for statement in inner_statements {
        let ast::Stmt::ExprStmt(statement) = statement else {
            return Ok(Answer::Holds(false));
        };
        let Some(ast::Expr::BinExpr(assignment)) = statement.expr() else {
            return Ok(Answer::Holds(false));
        };
        if !matches!(
            assignment.op_kind(),
            Some(ast::BinaryOp::Assignment {
                op: Some(ast::ArithOp::Add)
            })
        ) || !matches!(assignment.rhs(), Some(ast::Expr::Literal(_)))
        {
            return Ok(Answer::Holds(false));
        }
        match assignment.lhs() {
            Some(ast::Expr::PrefixExpr(prefix))
                if prefix.op_kind() == Some(ast::UnaryOp::Deref) =>
            {
                let Some(ast::Expr::PathExpr(path)) = prefix.expr() else {
                    return Ok(Answer::Holds(false));
                };
                let path = path.path().ok_or(Reason::NoNode)?;
                let Some(ra_ap_hir::PathResolution::Local(target)) = sema.resolve_path(&path)
                else {
                    return Err(Reason::Unresolved);
                };
                if !target.is_param(sema.db) {
                    return Ok(Answer::Holds(false));
                }
                if let Some(local) = local {
                    mutated |= target == *local;
                } else if receiver.is_some() && path.syntax().text().to_string() == "self" {
                    mutated = true;
                }
            }
            Some(ast::Expr::FieldExpr(field)) => {
                let is_self_field = field
                    .expr()
                    .is_some_and(|expression| expression.syntax().text().to_string() == "self");
                if !is_self_field {
                    return Ok(Answer::Holds(false));
                }
                mutated |= receiver.is_some();
            }
            _ => return Ok(Answer::Holds(false)),
        }
        found_assignment = true;
    }
    if !found_assignment {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(!mutated))
}

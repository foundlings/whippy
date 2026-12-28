//! Prove the receiver identity and, for closure predicates, an invertible body.
use ra_ap_hir::{LangItem, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, HasArgList},
};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

use crate::{answer::node, collection_use::standard, definition};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    if let Some(call) = node::<ast::MethodCallExpr>(source, span) {
        return predicate(sema, &call, 4).map(Answer::Holds);
    }
    let call = node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let Some(token) = crate::assertion_condition::method(sema, &call)? else {
        return Ok(Answer::Holds(false));
    };
    let mut resolved = false;
    for expanded in sema.descend_into_macros(token) {
        let Some(method) = expanded
            .parent()
            .and_then(|name| name.parent())
            .and_then(ast::MethodCallExpr::cast)
        else {
            continue;
        };
        if predicate(sema, &method, 1)? {
            return Ok(Answer::Holds(true));
        }
        resolved = true;
    }
    if resolved {
        Ok(Answer::Holds(false))
    } else {
        Err(Reason::Unresolved)
    }
}

fn predicate(sema: &Sema<'_>, call: &ast::MethodCallExpr, depth: u8) -> Result<bool, Reason> {
    let Some(depth) = depth.checked_sub(1) else {
        return Ok(false);
    };
    let Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        name,
    } = definition::method(sema, call).ok_or(Reason::Unresolved)?
    else {
        return Ok(false);
    };
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
    // Autoderef of a reference or smart pointer is insufficient for this lint.
    if !standard(sema, &info.original, &[path.as_str()]) {
        return Ok(false);
    }
    let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
    match (path.as_str(), name.as_str(), args.next(), args.next()) {
        ("option::Option", "is_some" | "is_none", None, None)
        | ("result::Result", "is_ok" | "is_err", None, None) => Ok(true),
        (
            "option::Option",
            "is_some_and" | "is_none_or",
            Some(ast::Expr::ClosureExpr(closure)),
            None,
        ) => {
            let mut body = closure.body().ok_or(Reason::NoNode)?;
            while let ast::Expr::ParenExpr(group) = body {
                body = group.expr().ok_or(Reason::NoNode)?;
            }
            match body {
                ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Not) => {
                    let inner = prefix.expr().ok_or(Reason::NoNode)?;
                    Ok(sema
                        .type_of_expr(&inner)
                        .ok_or(Reason::UnknownType)?
                        .original
                        .is_bool())
                },
                ast::Expr::BinExpr(binary)
                    if matches!(binary.op_kind(), Some(ast::BinaryOp::CmpOp(_))) =>
                {
                    let left = binary.lhs().ok_or(Reason::NoNode)?;
                    let ty = sema
                        .type_of_expr(&left)
                        .ok_or(Reason::UnknownType)?
                        .original;
                    if ty.contains_unknown() {
                        return Err(Reason::UnknownType);
                    }
                    let scope = sema.scope(left.syntax()).ok_or(Reason::Unresolved)?;
                    let ord = Trait::lang(sema.db, scope.krate(), LangItem::Ord)
                        .ok_or(Reason::Unresolved)?;
                    Ok(ty.impls_trait(sema.db, ord, &[]))
                },
                ast::Expr::MethodCallExpr(inner) => predicate(sema, &inner, depth),
                _ => Ok(false),
            }
        },
        _ => Ok(false),
    }
}

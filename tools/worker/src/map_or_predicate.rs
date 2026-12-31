//! Evidence for replacing a boolean map_or with a comparison or predicate.
use crate::iterator_maps::{Container, Sema, method_owner, simple_tail};
use ra_ap_hir::{LangItem, Trait};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, MapOr, Reason, Span};

fn comparable(sema: &Sema<'_>, call: &ast::MethodCallExpr, body: &ast::Expr) -> bool {
    let ast::Expr::BinExpr(binary) = body else {
        return false;
    };
    let Some(receiver) = call.receiver().and_then(|expr| sema.type_of_expr(&expr)) else {
        return false;
    };
    if receiver.has_adjustment() || receiver.original.contains_unknown() {
        return false;
    }
    let Some(left) = binary.lhs().and_then(|expr| sema.type_of_expr(&expr)) else {
        return false;
    };
    let Some(right) = binary.rhs().and_then(|expr| sema.type_of_expr(&expr)) else {
        return false;
    };
    // The two shared strings can carry different inferred regions.
    let string = |ty: &ra_ap_hir::Type<'_>| {
        matches!(ty.as_reference(),
        Some((inner, ra_ap_hir::Mutability::Shared)) if inner.is_str())
    };
    if (left.original != right.original && !(string(&left.original) && string(&right.original)))
        || !left.original.is_copy(sema.db)
    {
        return false;
    }
    let Some(eq) = sema
        .scope(call.syntax())
        .and_then(|scope| Trait::lang(sema.db, scope.krate(), LangItem::PartialEq))
    else {
        return false;
    };
    receiver
        .original
        .impls_trait(sema.db, eq, std::slice::from_ref(&receiver.original))
}

fn inspect(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<Option<MapOr>, Reason> {
    let Some(owner @ (Container::Option | Container::Result)) = method_owner(sema, call)? else {
        return Ok(None);
    };
    let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
    let default = args.next().ok_or(Reason::NoNode)?;
    let mapping = args.next().ok_or(Reason::NoNode)?;
    let mut compare = false;
    if let ast::Expr::ClosureExpr(closure) = mapping {
        let body = simple_tail(closure.body().ok_or(Reason::NoNode)?, false)?;
        // Opposite Result constants have their own method-level diagnostic.
        if owner == Container::Result
            && let Some(value) = crate::assertion_constant::boolean(sema, &body)
            && *value.value() != (default.syntax().text() == "true")
        {
            return Ok(None);
        }
        // The written rule separately proves that removing the block
        // preserves evaluation of every nontrivial statement.
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only recognized callback bodies expose a predicate tail"
        )]
        let tail = match &body {
            ast::Expr::BlockExpr(block) => block.tail_expr(),
            _ => None,
        };
        compare = comparable(sema, call, tail.as_ref().unwrap_or(&body));
    }
    Ok(match (owner, compare) {
        (Container::Option, true) => Some(MapOr::ComparableOption),
        (Container::Option, false) => Some(MapOr::Option),
        (Container::Result, true) => Some(MapOr::ComparableResult),
        (Container::Result, false) => Some(MapOr::Result),
        (Container::Iterator, _) => None,
    })
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    crate::macro_operand::written_operand(sema, source, span, |expr| {
        let ast::Expr::MethodCallExpr(call) = expr else {
            return None;
        };
        (call.name_ref()?.text() == "map_or").then(|| inspect(sema, &call).map(Answer::MapOr))
    })
    .unwrap_or(Err(Reason::NoNode))
}

//! Find raw pointer parameters used by unsafe operations in standard print macros.
use std::collections::HashSet;

use ra_ap_hir::{
    AsAssocItem, AssocItemContainer, CallableKind, Local, ModuleDef, PathResolution, Semantics,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, TextRange, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, candidate::Exported};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub(crate) fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    known: &mut Exported,
) -> Result<Answer, Reason> {
    let name = node::<ast::Name>(source, span).ok_or(Reason::NoNode)?;
    let syntax = name
        .syntax()
        .parent()
        .and_then(ast::Fn::cast)
        .ok_or(Reason::NoNode)?;
    let function = sema.to_def(&syntax).ok_or(Reason::Unresolved)?;
    if function.is_unsafe(sema.db) || !exported(sema, function, known) {
        return Ok(Answer::Spans(Vec::new()));
    }
    let body = syntax.body().ok_or(Reason::NoNode)?;
    let pointers = syntax
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .filter_map(|parameter| {
            let ast::Pat::IdentPat(pattern) = parameter.pat()? else {
                return None;
            };
            let local = sema.to_def(&pattern)?;
            local.ty(sema.db).is_raw_ptr().then_some(local)
        })
        .collect::<HashSet<_>>();
    if pointers.is_empty() {
        return Ok(Answer::Spans(Vec::new()));
    }
    let mut ranges = std::collections::BTreeSet::new();
    let parameter_names = syntax
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .filter_map(|parameter| {
            let ast::Pat::IdentPat(pattern) = parameter.pat()? else {
                return None;
            };
            let local = sema.to_def(&pattern)?;
            pointers
                .contains(&local)
                .then(|| pattern.name().map(|name| name.text().to_owned()))
                .flatten()
        })
        .collect::<HashSet<_>>();
    for token in body
        .syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| token.kind() == ra_ap_syntax::SyntaxKind::IDENT)
        .filter(|token| parameter_names.contains(token.text()))
    {
        let Some(call) = token.parent_ancestors().find_map(ast::MacroCall::cast) else {
            continue;
        };
        if crate::macro_operand::builtin_macro(sema, &call)
            .is_none_or(|item| item.name(sema.db).as_str() != "println")
        {
            continue;
        }
        for expanded in sema.descend_into_macros(token.clone()) {
            let Some(path) = expanded.parent_ancestors().find_map(ast::PathExpr::cast) else {
                continue;
            };
            let expression = ast::Expr::PathExpr(path.clone());
            if !pointer_local(sema, &expression, &pointers) {
                continue;
            }
            if unsafe_pointer_operation(sema, &path) {
                ranges.insert(token.text_range());
            }
        }
    }
    let spans = ranges
        .into_iter()
        .map(|range| Span {
            start: range.start().into(),
            end: range.end().into(),
        })
        .collect::<Vec<_>>();
    Ok(Answer::Spans(spans))
}

fn exported(sema: &Sema<'_>, function: ra_ap_hir::Function, known: &mut Exported) -> bool {
    match function
        .as_assoc_item(sema.db)
        .map(|item| item.container(sema.db))
    {
        Some(AssocItemContainer::Trait(owner)) => known.contains(
            sema,
            function.module(sema.db).krate(sema.db),
            ModuleDef::Trait(owner),
        ),
        None | Some(AssocItemContainer::Impl(_)) => {
            crate::candidate::exported(sema, function, known)
        },
    }
}

fn pointer_local(sema: &Sema<'_>, expression: &ast::Expr, pointers: &HashSet<Local>) -> bool {
    let ast::Expr::PathExpr(path) = expression else {
        return false;
    };
    matches!(
        path.path().and_then(|path| sema.resolve_path(&path)),
        Some(PathResolution::Local(local)) if pointers.contains(&local)
    )
}

fn unsafe_pointer_operation(
    sema: &Sema<'_>,
    path: &ast::PathExpr,
) -> bool {
    for ancestor in path.syntax().ancestors().skip(1) {
        if let Some(prefix) = ast::PrefixExpr::cast(ancestor.clone())
            && prefix.op_kind() == Some(ast::UnaryOp::Deref)
            && prefix.expr().is_some_and(|expr| expr.syntax() == path.syntax())
        {
            return true;
        }
        if let Some(method) = ast::MethodCallExpr::cast(ancestor.clone())
            && method
                .name_ref()
                .is_some_and(|name| matches!(name.text(), "as_ref" | "as_mut"))
            && method
                .receiver()
                .is_some_and(|receiver| receiver.syntax() == path.syntax())
            && sema
                .resolve_method_call(&method)
                .is_some_and(|callee| callee.is_unsafe(sema.db))
        {
            return true;
        }
        if let Some(call) = ast::CallExpr::cast(ancestor)
            && call.arg_list().is_some_and(|arguments| {
                arguments
                    .args()
                    .any(|argument| argument.syntax() == path.syntax())
            })
            && call
                .expr()
                .and_then(|callee| sema.resolve_expr_as_callable(&callee))
                .is_some_and(|callable| {
                    matches!(callable.kind(), CallableKind::Function(callee)
                        if callee.is_unsafe(sema.db))
                })
        {
            return true;
        }
    }
    false
}

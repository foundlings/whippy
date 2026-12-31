//! Distinguish a local parameter from a unit constructor or constant pattern.
use ra_ap_hir::{PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, NodeOrToken, SyntaxKind, ast};
use whippy_evidence::{Answer, Origin, Reason, Span};
use crate::{answer::node, definition};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &ast::SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let (local, mut owner) = if let Some(binding) = node::<ast::IdentPat>(source, span) {
        if sema.resolve_bind_pat_to_const(&binding).is_some() {
            return Ok(Answer::Holds(false));
        }
        (
            sema.to_def(&binding).ok_or(Reason::Unresolved)?,
            binding.syntax().ancestors(),
        )
    } else if let Some(path) = node::<ast::PathExpr>(source, span) {
        let written_path = path.path().ok_or(Reason::NoNode)?;
        let local = match sema.resolve_path(&written_path) {
            Some(PathResolution::Local(local)) => local,
            Some(
                PathResolution::Def(_)
                | PathResolution::TypeParam(_)
                | PathResolution::ConstParam(_)
                | PathResolution::SelfType(_)
                | PathResolution::BuiltinAttr(_)
                | PathResolution::ToolModule(_)
                | PathResolution::DeriveHelper(_),
            ) => return Ok(Answer::Holds(false)),
            None => return Err(Reason::Unresolved),
        };
        (local, path.syntax().ancestors())
    } else {
        return Err(Reason::NoNode);
    };
    if !local.is_param(sema.db) {
        return Ok(Answer::Holds(false));
    }
    let body = owner
        .find_map(ast::Fn::cast)
        .and_then(|function| function.body())
        .ok_or(Reason::NoNode)?;
    for child in body.syntax().descendants() {
        if ast::Attr::can_cast(child.kind()) {
            return Err(Reason::OpaqueParameterUse);
        }
        let Some(call) = ast::MacroCall::cast(child) else {
            continue;
        };
        let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
        if definition::origin(sema.db, item.module(sema.db).krate(sema.db)) != Origin::Builtin
            || !matches!(
                item.name(sema.db).as_str(),
                "println" | "eprintln" | "panic" | "todo" | "unreachable" | "unimplemented"
            )
            || call
                .token_tree()
                .ok_or(Reason::NoNode)?
                .syntax()
                .descendants_with_tokens()
                .filter_map(NodeOrToken::into_token)
                .any(|token| token.kind() == SyntaxKind::BANG)
        {
            return Err(Reason::OpaqueParameterUse);
        }
    }
    Ok(Answer::Holds(true))
}

//! Prove that a written `ref` binding adds a shared reference to a shared reference.
use ra_ap_hir::Mutability;
use ra_ap_ide_db::{defs::Definition, search::{FileReferenceNode, SearchScope}};
use ra_ap_syntax::{AstNode, NodeOrToken, SourceFile, SyntaxKind, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer, extraction::Sema};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let binding = answer::node::<ast::IdentPat>(source, span).ok_or(Reason::NoNode)?;
    if binding.ref_token().is_none() || binding.mut_token().is_some() || binding.pat().is_some() {
        return Ok(Answer::Holds(false));
    }
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    if local.primary_source(sema.db).file().is_macro() {
        return Ok(Answer::Holds(false));
    }
    let Some((referent, Mutability::Shared)) = local.ty(sema.db).as_reference() else {
        return Ok(Answer::Holds(false));
    };
    if !matches!(referent.as_reference(), Some((_, Mutability::Shared))) {
        return Ok(Answer::Holds(false));
    }
    let owner = binding
        .syntax()
        .ancestors()
        .find(|node| ast::Fn::can_cast(node.kind()) || ast::ClosureExpr::can_cast(node.kind()))
        .ok_or(Reason::NoNode)?;
    let owner_range = sema.original_range(&owner);
    let scope = SearchScope::file_range(owner_range);
    let written_name = binding.name().ok_or(Reason::NoNode)?.text().to_string();
    let written_uses = owner
        .descendants()
        .filter_map(ast::PathExpr::cast)
        .filter(|path| {
            path.path()
                .and_then(|path| path.segment())
                .and_then(|segment| segment.name_ref())
                .is_some_and(|name| name.text() == written_name)
        })
        .count()
        + owner
            .descendants()
            .filter_map(ast::MacroCall::cast)
            .filter_map(|call| call.token_tree())
            .flat_map(|tree| tree.syntax().descendants_with_tokens())
            .filter(|element| {
                matches!(element, NodeOrToken::Token(token)
                    if token.kind() == SyntaxKind::IDENT && token.text() == written_name)
            })
            .count();
    let mut resolved_uses = 0;
    let mut always_dereferenced = true;
    let mut supported = true;
    Definition::Local(local)
        .usages(sema)
        .in_scope(&scope)
        .search(&mut |_, reference| {
            match reference.name {
                FileReferenceNode::NameRef(name) => {
                    resolved_uses += 1;
                    let mut dereferenced = false;
                    let direct_context = if let Some(path) =
                        name.syntax().ancestors().find_map(ast::PathExpr::cast)
                    {
                        let mut node = path.syntax().clone();
                        let context = loop {
                            let Some(parent) = node.parent() else {
                                break None;
                            };
                            if ast::ParenExpr::can_cast(parent.kind()) {
                                node = parent;
                                continue;
                            }
                            if let Some(prefix) = ast::PrefixExpr::cast(parent.clone())
                                && prefix.op_kind() == Some(ast::UnaryOp::Deref)
                                && prefix.expr().is_some_and(|expr| expr.syntax() == node)
                            {
                                dereferenced = true;
                                node = parent;
                                continue;
                            }
                            break Some(parent);
                        };
                        context.is_some_and(|parent| {
                            ast::ArgList::can_cast(parent.kind())
                                || ast::MacroCall::can_cast(parent.kind())
                                || ast::MatchArm::can_cast(parent.kind())
                                || ast::LetStmt::can_cast(parent.kind())
                                || ast::ExprStmt::can_cast(parent.kind())
                                || ast::ReturnExpr::can_cast(parent.kind())
                                || ast::BlockExpr::can_cast(parent.kind())
                        })
                    } else {
                        name.syntax()
                            .ancestors()
                            .any(|ancestor| ast::MacroCall::can_cast(ancestor.kind()))
                    };
                    if !direct_context {
                        supported = false;
                    }
                    if !dereferenced {
                        always_dereferenced = false;
                    }
                },
                FileReferenceNode::FormatStringEntry(_, _) => supported = false,
            }
            false
        });
    Ok(Answer::Holds(
        written_uses == resolved_uses && resolved_uses > 0 && supported && !always_dereferenced,
    ))
}

//! Count resolved path uses of a private local function.
use ra_ap_hir::{AsAssocItem, AssocItemContainer, HasVisibility, Semantics, Visibility};
use ra_ap_ide_db::{RootDatabase, defs::Definition};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let written = node::<ast::Fn>(source, span).ok_or(Reason::NoNode)?;
    if written.body().is_none() {
        return Ok(Answer::Holds(false));
    }
    if written.visibility().is_some()
        || written.attrs().any(|attribute| {
            matches!(attribute.simple_name().as_deref(), Some("test" | "bench"))
        })
    {
        return Ok(Answer::Holds(false));
    }
    let function = sema.to_def(&written).ok_or(Reason::Unresolved)?;
    if function.visibility(sema.db) == Visibility::Public {
        return Ok(Answer::Holds(false));
    }
    if let Some(associated) = function.as_assoc_item(sema.db) {
        if matches!(associated.container(sema.db), AssocItemContainer::Impl(implementation) if implementation.trait_(sema.db).is_some()) {
            return Ok(Answer::Holds(false));
        }
    }
    let definition = Definition::Function(function);
    let mut count = 0_u8;
    definition.usages(sema).search(&mut |_, reference| {
        let is_path = match reference.name.syntax().into_node() {
            Some(node) => node.ancestors().any(|ancestor| ast::PathExpr::cast(ancestor).is_some()),
            None => false,
        };
        if is_path {
            count = count.saturating_add(1);
        }
        count > 1
    });
    Ok(Answer::Holds(count == 1))
}

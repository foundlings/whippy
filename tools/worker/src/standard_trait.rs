use crate::{answer::node, extraction::Sema};
use ra_ap_hir::{LangItem, ModuleDef, PathResolution, Trait};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span, StandardTrait};

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    standard: StandardTrait,
) -> Result<Answer, Reason> {
    let path = node::<ast::Path>(source, span).ok_or(Reason::NoNode)?;
    let resolved = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::Trait(resolved)) = resolved else {
        return Ok(Answer::Holds(false));
    };
    let scope = sema.scope(path.syntax()).ok_or(Reason::Unresolved)?;
    let lang_item = match standard {
        StandardTrait::Drop => LangItem::Drop,
    };
    let expected = Trait::lang(sema.db, scope.krate(), lang_item).ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(resolved == expected))
}

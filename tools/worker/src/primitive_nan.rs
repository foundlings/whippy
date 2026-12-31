use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let path = crate::answer::node::<ast::Path>(source, span).ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::Const(constant)) = resolution else {
        return Ok(Answer::Holds(false));
    };
    let Some(owner) = crate::epsilon::float_owner(sema, constant) else {
        return Ok(Answer::Holds(false));
    };
    let primitive = owner.name();
    let name = constant.name(sema.db).ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(
        matches!(primitive.as_str(), "f32" | "f64") && name.as_str() == "NAN",
    ))
}

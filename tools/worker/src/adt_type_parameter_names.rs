use ra_ap_hir::{GenericDef, GenericParam, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub(crate) fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let target = crate::answer::node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let ast::Type::PathType(target) = target else {
        return Err(Reason::NoNode);
    };
    let path = target.path().ok_or(Reason::NoNode)?;
    if path.qualifier().is_some() {
        return Err(Reason::Unresolved);
    }
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::Adt(adt)) = resolution else {
        return Err(Reason::Unresolved);
    };
    let names = GenericDef::Adt(adt)
        .params(sema.db)
        .into_iter()
        .filter_map(|parameter| match parameter {
            GenericParam::TypeParam(parameter) => Some(parameter.name(sema.db).as_str().to_owned()),
            GenericParam::LifetimeParam(_) | GenericParam::ConstParam(_) => None,
        })
        .collect();
    Ok(Answer::AdtTypeParameterNames(names))
}

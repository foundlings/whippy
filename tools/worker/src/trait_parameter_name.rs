use ra_ap_hir::{HasSource, ModuleDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasName};
use whippy_evidence::{Answer, Reason, Span};

pub fn renamed(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let binding = crate::answer::node::<ast::IdentPat>(source, span).ok_or(Reason::NoNode)?;
    let parameter = binding
        .syntax()
        .parent()
        .and_then(ast::Param::cast)
        .ok_or(Reason::NoNode)?;
    let parameters = parameter
        .syntax()
        .parent()
        .and_then(ast::ParamList::cast)
        .ok_or(Reason::NoNode)?;
    let owner = parameters
        .syntax()
        .parent()
        .and_then(ast::Fn::cast)
        .ok_or(Reason::NoNode)?;
    let position = parameters
        .params()
        .position(|entry| entry == parameter)
        .ok_or(Reason::NoNode)?;
    let function = sema.to_def(&owner).ok_or(Reason::Unresolved)?;
    let Some(ModuleDef::Function(declared)) =
        crate::listed::declared(sema.db, ModuleDef::Function(function))
    else {
        return Err(Reason::Unresolved);
    };
    let declaration = declared.source(sema.db).ok_or(Reason::Unresolved)?.value;
    let declared_parameters = declaration.param_list().ok_or(Reason::NoNode)?;
    let old_parameter = declared_parameters
        .params()
        .nth(position)
        .ok_or(Reason::NoNode)?;
    let original = match old_parameter.pat() {
        Some(ast::Pat::IdentPat(pattern)) => pattern.name(),
        Some(ast::Pat::WildcardPat(_)) => None,
        _ => return Err(Reason::Unresolved),
    };
    let written = binding.name().ok_or(Reason::NoNode)?;
    Ok(Answer::Holds(original.is_none_or(|name| {
        name.text().trim_start_matches("r#") != written.text().trim_start_matches("r#")
    })))
}

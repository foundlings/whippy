//! Resolve destructuring assignments without treating record updates as patterns.
use ra_ap_hir::{Adt, ModuleDef, PathResolution, Variant};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::{Answer, Reason};

pub fn of(sema: &crate::extraction::Sema<'_>, record: &ast::RecordExpr) -> Result<Answer, Reason> {
    let path = record.path().ok_or(Reason::NoNode)?;
    let Some(PathResolution::Def(ModuleDef::Adt(Adt::Struct(item)))) = sema.resolve_path(&path)
    else {
        return Err(Reason::Unresolved);
    };
    let module = sema
        .scope(record.syntax())
        .ok_or(Reason::Unresolved)?
        .module();
    let fields = record.record_expr_field_list().ok_or(Reason::NoNode)?;
    let written = fields.fields().map(|field| {
        sema.resolve_record_field(&field)
            .map(|(declared, _, _)| declared)
            .ok_or(Reason::Unresolved)
    });
    crate::unnecessary_rest_pattern::classify(sema, module, Variant::Struct(item), written)
}

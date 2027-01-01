//! Resolve ordered, single-use locals from a single destructuring pattern.
use ra_ap_hir::{PathResolution, Semantics, Type};
use ra_ap_ide_db::{RootDatabase, defs::Definition, search::SearchScope};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Reason;

type Sema<'db> = Semantics<'db, RootDatabase>;

pub(super) fn matches(
    sema: &Sema<'_>,
    elements: &[ast::Expr],
    destination: &Type<'_>,
) -> Result<bool, Reason> {
    let Some(ast::Expr::PathExpr(first)) = elements.first() else {
        return Ok(false);
    };
    let path = first.path().ok_or(Reason::NoNode)?;
    let Some(PathResolution::Local(local)) = sema.resolve_path(&path) else {
        return Ok(false);
    };
    let source = local.primary_source(sema.db);
    if source.file().is_macro() {
        return Err(Reason::Unresolved);
    }
    sema.parse_or_expand(source.source.file_id);
    let binding = source.as_ident_pat().ok_or(Reason::Unresolved)?;
    let Some(pattern) = binding.syntax().parent().and_then(ast::Pat::cast) else {
        return Ok(false);
    };
    let fields = match &pattern {
        ast::Pat::TuplePat(tuple) => tuple.fields(),
        ast::Pat::SlicePat(slice) => slice.pats(),
        _ => return Ok(false),
    };
    let src = sema
        .type_of_pat(&pattern)
        .ok_or(Reason::UnknownType)?
        .original;
    if src.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let (tuple, array) = match &pattern {
        ast::Pat::TuplePat(_) => (&src, destination),
        ast::Pat::SlicePat(_) => (destination, &src),
        _ => return Ok(false),
    };
    let Some((element, length)) = array.as_array(sema.db) else {
        return Ok(false);
    };
    let types = tuple.tuple_fields(sema.db);
    if length != elements.len() || types.len() != length || types.iter().any(|ty| *ty != element) {
        return Ok(false);
    }
    let scope = SearchScope::single_file(sema.original_range(pattern.syntax()).file_id);
    let mut fields = fields;
    for expr in elements {
        let (Some(ast::Pat::IdentPat(field)), ast::Expr::PathExpr(path)) = (fields.next(), expr)
        else {
            return Ok(false);
        };
        if field.pat().is_some() || field.ref_token().is_some() {
            return Ok(false);
        }
        let local = sema.to_def(&field).ok_or(Reason::Unresolved)?;
        if sema.resolve_path(&path.path().ok_or(Reason::NoNode)?)
            != Some(PathResolution::Local(local))
        {
            return Ok(false);
        }
        let mut uses = 0;
        Definition::Local(local)
            .usages(sema)
            .in_scope(&scope)
            .search(&mut |_, _| {
                uses += 1;
                uses > 1
            });
        match uses {
            0 => return Err(Reason::Unresolved),
            1 => {},
            _ => return Ok(false),
        }
    }
    Ok(fields.next().is_none())
}

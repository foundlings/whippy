//! A final catch-all must cover a known variant, even for a foreign open enum.
use ra_ap_hir::{HasAttrs as _, Adt, EnumVariant, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasAttrs},
};
use whippy_evidence::{Answer, Reason, Span, Wildcard};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn whole(sema: &Sema<'_>, pat: &ast::Pat) -> bool {
    if let ast::Pat::IdentPat(binding) = pat {
        return binding.pat().is_none()
            && sema.resolve_bind_pat_to_const(binding).is_none()
            && sema.to_def(binding).is_some();
    }
    matches!(pat, ast::Pat::WildcardPat(_) | ast::Pat::RestPat(_))
}

fn covered(
    sema: &Sema<'_>,
    pat: &ast::Pat,
    remaining: &mut Vec<EnumVariant>,
) -> Result<(), Reason> {
    use ast::Pat;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "unsupported pattern forms lack evidence"
    )]
    let path = match pat {
        Pat::OrPat(or) => {
            for part in or.pats() {
                covered(sema, &part, remaining)?;
            }
            return Ok(());
        },
        Pat::RefPat(p) => return covered(sema, &p.pat().ok_or(Reason::NoNode)?, remaining),
        Pat::PathPat(p) => p.path(),
        Pat::TupleStructPat(p) => {
            if !p.fields().all(|field| whole(sema, &field)) {
                return Ok(());
            }
            p.path()
        },
        Pat::RecordPat(p) => {
            for field in p.record_pat_field_list().ok_or(Reason::NoNode)?.fields() {
                if !whole(sema, &field.pat().ok_or(Reason::NoNode)?) {
                    return Ok(());
                }
            }
            p.path()
        },
        Pat::IdentPat(p) => {
            if let Some(ModuleDef::EnumVariant(v)) = sema.resolve_bind_pat_to_const(p) {
                remaining.retain(|other| *other != v);
                return Ok(());
            }
            return Err(Reason::Unresolved);
        },
        _ => return Err(Reason::Unresolved),
    }
    .ok_or(Reason::NoNode)?;
    let Some(PathResolution::Def(ModuleDef::EnumVariant(v))) = sema.resolve_path(&path) else {
        return Err(Reason::Unresolved);
    };
    remaining.retain(|other| *other != v);
    Ok(())
}

pub fn of(sema: &Sema<'_>, source: &ast::SourceFile, span: Span) -> Result<Answer, Reason> {
    let expr = crate::answer::node::<ast::MatchExpr>(source, span).ok_or(Reason::NoNode)?;
    let mut arms = expr
        .match_arm_list()
        .ok_or(Reason::NoNode)?
        .arms()
        .collect::<Vec<_>>();
    let last = arms.pop().ok_or(Reason::NoNode)?;
    let pat = last.pat().ok_or(Reason::NoNode)?;
    let start = pat.syntax().text_range().start().into();
    let mut inner = pat;
    while let ast::Pat::RefPat(reference) = &inner {
        inner = reference.pat().ok_or(Reason::NoNode)?;
    }
    if !whole(sema, &inner) || last.guard().is_some() {
        return Ok(Answer::Wildcard(Wildcard::None));
    }
    let subject = expr.expr().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&subject)
        .ok_or(Reason::UnknownType)?
        .original;
    let Some(Adt::Enum(enumeration)) = ty.strip_references().as_adt() else {
        return Ok(Answer::Wildcard(Wildcard::None));
    };
    let owner = enumeration.module(sema.db).krate(sema.db);
    if owner.is_builtin(sema.db) {
        let path = ModuleDef::Adt(Adt::Enum(enumeration))
            .canonical_path(sema.db, owner.edition(sema.db))
            .ok_or(Reason::Unresolved)?;
        if matches!(path.as_str(), "option::Option" | "result::Result") {
            return Ok(Answer::Wildcard(Wildcard::None));
        }
    }
    let mut remaining = enumeration.variants(sema.db);
    for arm in arms {
        if arm.attrs().next().is_some() {
            return Err(Reason::Unresolved);
        }
        if arm.guard().is_none() {
            covered(sema, &arm.pat().ok_or(Reason::NoNode)?, &mut remaining)?;
        }
    }
    let open = enumeration.attrs(sema.db).is_non_exhaustive();
    if open && sema.scope(expr.syntax()).ok_or(Reason::Unresolved)?.krate() != owner {
        remaining.retain(|variant| !variant.attrs(sema.db).is_doc_hidden());
    }
    Ok(Answer::Wildcard(match remaining.as_slice() {
        [] => Wildcard::None,
        [_] if !open => Wildcard::Single { start },
        [_, ..] => Wildcard::MultipleOrOpen { start },
    }))
}

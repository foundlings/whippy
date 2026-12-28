//! A final catch-all must cover a known variant, even for a foreign open enum.
use ra_ap_hir::{HasAttrs as _, Adt, EnumVariant, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasAttrs},
};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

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
        Pat::PathPat(p) => p.path(),
        Pat::TupleStructPat(p) => p.path(),
        Pat::RecordPat(p) => p.path(),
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
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only wildcards and bindings qualify"
    )]
    let catch = match &pat {
        ast::Pat::WildcardPat(_) => true,
        ast::Pat::IdentPat(id) => {
            id.pat().is_none()
                && sema.resolve_bind_pat_to_const(id).is_none()
                && sema.to_def(id).is_some()
        },
        _ => false,
    };
    if !catch || last.guard().is_some() {
        return Ok(Answer::Offsets(Vec::new()));
    }
    let subject = expr.expr().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&subject)
        .ok_or(Reason::UnknownType)?
        .original;
    let Some(Adt::Enum(enumeration)) = ty.strip_references().as_adt() else {
        return Ok(Answer::Offsets(Vec::new()));
    };
    let mut remaining = enumeration.variants(sema.db);
    for arm in arms {
        if arm.attrs().next().is_some() {
            return Err(Reason::Unresolved);
        }
        if arm.guard().is_none() {
            covered(sema, &arm.pat().ok_or(Reason::NoNode)?, &mut remaining)?;
        }
    }
    if enumeration.attrs(sema.db).is_non_exhaustive()
        && sema.scope(expr.syntax()).ok_or(Reason::Unresolved)?.krate()
            != enumeration.module(sema.db).krate(sema.db)
    {
        remaining.retain(|variant| !variant.attrs(sema.db).is_doc_hidden());
    }
    Ok(Answer::Offsets(if remaining.is_empty() {
        Vec::new()
    } else {
        vec![pat.syntax().text_range().start().into()]
    }))
}

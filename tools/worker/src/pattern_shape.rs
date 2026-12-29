//! Resolve written patterns without making exhaustiveness guesses from names.
use ra_ap_hir::{Adt, EnumVariant, HasAttrs as _, ModuleDef, PathResolution, Semantics, StructKind};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs},
};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn constructor(sema: &Sema<'_>, path: Option<ast::Path>) -> Result<ModuleDef, Reason> {
    let path = path.ok_or(Reason::NoNode)?;
    let PathResolution::Def(definition) = sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    else {
        return Err(Reason::Unresolved);
    };
    Ok(definition)
}

fn same_crate(sema: &Sema<'_>, pattern: &SyntaxNode, variant: EnumVariant) -> Result<bool, Reason> {
    let scope = sema.scope(pattern).ok_or(Reason::Unresolved)?;
    Ok(scope.krate() == variant.module(sema.db).krate(sema.db))
}

fn permitted_variant(
    sema: &Sema<'_>,
    pattern: &SyntaxNode,
    variant: EnumVariant,
) -> Result<bool, Reason> {
    Ok(!variant.attrs(sema.db).is_non_exhaustive() || same_crate(sema, pattern, variant)?)
}

pub fn unit_variant(
    sema: &Sema<'_>,
    source: &ast::SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let pattern = crate::answer::node::<ast::RecordPat>(source, span).ok_or(Reason::NoNode)?;
    let ModuleDef::EnumVariant(variant) = constructor(sema, pattern.path())? else {
        return Ok(Answer::Holds(false));
    };
    let holds = variant.kind(sema.db) == StructKind::Unit
        && permitted_variant(sema, pattern.syntax(), variant)?;
    Ok(Answer::Holds(holds))
}

enum ConstructorSyntax {
    Tuple,
    Braced,
}

impl ConstructorSyntax {
    fn accepts(self, kind: StructKind) -> bool {
        match self {
            Self::Tuple => kind == StructKind::Tuple,
            Self::Braced => matches!(kind, StructKind::Tuple | StructKind::Record),
        }
    }
}

fn irrefutable_constructor(
    sema: &Sema<'_>,
    pattern: &SyntaxNode,
    definition: ModuleDef,
    shape: ConstructorSyntax,
) -> Result<bool, Reason> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only constructors can make the pattern irrefutable"
    )]
    match definition {
        ModuleDef::Adt(Adt::Struct(item)) => Ok(shape.accepts(item.kind(sema.db))),
        ModuleDef::EnumVariant(variant) => {
            let enumeration = variant.parent_enum(sema.db);
            Ok(shape.accepts(variant.kind(sema.db))
                && enumeration.variants(sema.db).len() == 1
                && permitted_variant(sema, pattern, variant)?
                && (!enumeration.attrs(sema.db).is_non_exhaustive()
                    || same_crate(sema, pattern, variant)?))
        },
        _ => Ok(false),
    }
}

fn binding(sema: &Sema<'_>, ident: &ast::IdentPat) -> bool {
    sema.resolve_bind_pat_to_const(ident).is_none() && sema.to_def(ident).is_some()
}

pub fn infallible_tuple(
    sema: &Sema<'_>,
    source: &ast::SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let pattern = crate::answer::node::<ast::TupleStructPat>(source, span).ok_or(Reason::NoNode)?;
    let definition = constructor(sema, pattern.path())?;
    if !irrefutable_constructor(sema, pattern.syntax(), definition, ConstructorSyntax::Tuple)? {
        return Ok(Answer::Holds(false));
    }
    let holds = pattern
        .syntax()
        .descendants()
        .find_map(ast::IdentPat::cast)
        .is_some_and(|ident| binding(sema, &ident));
    Ok(Answer::Holds(holds))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PatternPolicy {
    Binding,
    Iterator,
}

fn binds_or_discards(
    sema: &Sema<'_>,
    pat: &ast::Pat,
    policy: PatternPolicy,
) -> Result<bool, Reason> {
    use ast::Pat;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other pattern shapes have no irrefutability proof"
    )]
    match pat {
        Pat::WildcardPat(_) | Pat::RestPat(_) => Ok(true),
        Pat::IdentPat(ident) => Ok(binding(sema, ident)
            && match ident.pat() {
                Some(inner) => binds_or_discards(sema, &inner, policy)?,
                None => true,
            }),
        Pat::ParenPat(paren) => {
            binds_or_discards(sema, &paren.pat().ok_or(Reason::NoNode)?, policy)
        },
        Pat::TuplePat(tuple) => bind_fields(sema, tuple.fields(), policy),
        Pat::RefPat(reference) => {
            binds_or_discards(sema, &reference.pat().ok_or(Reason::NoNode)?, policy)
        },
        Pat::TupleStructPat(tuple) => {
            let definition = constructor(sema, tuple.path())?;
            if (policy == PatternPolicy::Iterator
                && matches!(definition, ModuleDef::EnumVariant(_)))
                || !irrefutable_constructor(
                    sema,
                    tuple.syntax(),
                    definition,
                    ConstructorSyntax::Tuple,
                )?
            {
                return Ok(false);
            }
            bind_fields(sema, tuple.fields(), policy)
        },
        Pat::RecordPat(record) => {
            let definition = constructor(sema, record.path())?;
            if (policy == PatternPolicy::Iterator
                && matches!(definition, ModuleDef::EnumVariant(_)))
                || !irrefutable_constructor(
                    sema,
                    record.syntax(),
                    definition,
                    ConstructorSyntax::Braced,
                )?
            {
                return Ok(false);
            }
            for field in record
                .record_pat_field_list()
                .ok_or(Reason::NoNode)?
                .fields()
            {
                if field.attrs().next().is_some()
                    || !binds_or_discards(sema, &field.pat().ok_or(Reason::NoNode)?, policy)?
                {
                    return Ok(false);
                }
            }
            Ok(true)
        },
        Pat::SlicePat(slice) if policy == PatternPolicy::Iterator => {
            let ty = sema.type_of_pat(pat).ok_or(Reason::UnknownType)?.original;
            let ty = ty.strip_references();
            if ty.is_slice() {
                let mut fields = slice.pats();
                return Ok(
                    matches!(fields.next(), Some(Pat::RestPat(_))) && fields.next().is_none()
                );
            }
            let Some((_, length)) = ty.as_array(sema.db) else {
                return Ok(false);
            };
            let minimum = slice
                .pats()
                .filter(|pat| !matches!(pat, Pat::RestPat(_)))
                .count();
            let has_rest = slice.pats().any(|pat| matches!(pat, Pat::RestPat(_)));
            Ok((length == minimum || (has_rest && length > minimum))
                && bind_fields(sema, slice.pats(), policy)?)
        },
        Pat::OrPat(or) if policy == PatternPolicy::Iterator => bind_fields(sema, or.pats(), policy),
        _ => Ok(false),
    }
}

fn bind_fields(
    sema: &Sema<'_>,
    fields: impl Iterator<Item = ast::Pat>,
    policy: PatternPolicy,
) -> Result<bool, Reason> {
    for field in fields {
        if !binds_or_discards(sema, &field, policy)? {
            return Ok(false);
        }
    }
    Ok(true)
}

pub fn single_binding(
    sema: &Sema<'_>,
    source: &ast::SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let pat = crate::answer::node::<ast::Pat>(source, span).ok_or(Reason::NoNode)?;
    binds_or_discards(sema, &pat, PatternPolicy::Binding).map(Answer::Holds)
}

pub fn iterator_binding(sema: &Sema<'_>, pat: &ast::Pat) -> Result<bool, Reason> {
    binds_or_discards(sema, pat, PatternPolicy::Iterator)
}

pub fn standard_variant(
    sema: &Sema<'_>,
    source: &ast::SourceFile,
    span: Span,
    expected: whippy_evidence::StandardVariant,
) -> Result<Answer, Reason> {
    let pattern = if let Some(pattern) = crate::answer::node::<ast::Pat>(source, span) {
        pattern
    } else if let Some(path) = crate::answer::node::<ast::PathExpr>(source, span) {
        let definition = constructor(sema, path.path())?;
        return Ok(Answer::Holds(standard_variant_definition(
            sema, definition, expected,
        )?));
    } else {
        return Err(Reason::NoNode);
    };
    Ok(Answer::Holds(standard_variant_pattern(
        sema, &pattern, expected,
    )?))
}

pub(crate) fn standard_variant_pattern(
    sema: &Sema<'_>,
    pattern: &ast::Pat,
    expected: whippy_evidence::StandardVariant,
) -> Result<bool, Reason> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other written patterns do not name a standard variant"
    )]
    let definition = match pattern {
        ast::Pat::TupleStructPat(pattern) => constructor(sema, pattern.path())?,
        ast::Pat::PathPat(pattern) => constructor(sema, pattern.path())?,
        ast::Pat::IdentPat(pattern) => {
            let Some(definition) = sema.resolve_bind_pat_to_const(pattern) else {
                return Ok(false);
            };
            definition
        },
        _ => return Ok(false),
    };
    standard_variant_definition(sema, definition, expected)
}

pub(crate) fn standard_variant_definition(
    sema: &Sema<'_>,
    definition: ModuleDef,
    expected: whippy_evidence::StandardVariant,
) -> Result<bool, Reason> {
    use whippy_evidence::StandardVariant;
    let ModuleDef::EnumVariant(variant) = definition else {
        return Ok(false);
    };
    let enumeration = variant.parent_enum(sema.db);
    let owner = enumeration.module(sema.db).krate(sema.db);
    if !owner.is_builtin(sema.db) {
        return Ok(false);
    }
    let path = ModuleDef::Adt(enumeration.into())
        .canonical_path(sema.db, owner.edition(sema.db))
        .ok_or(Reason::Unresolved)?;
    let (enum_path, name) = match expected {
        StandardVariant::OptionSome => ("option::Option", "Some"),
        StandardVariant::OptionNone => ("option::Option", "None"),
        StandardVariant::ResultOk => ("result::Result", "Ok"),
        StandardVariant::ResultErr => ("result::Result", "Err"),
        StandardVariant::PollReady => ("task::poll::Poll", "Ready"),
        StandardVariant::PollPending => ("task::poll::Poll", "Pending"),
        StandardVariant::IpV4 => ("net::ip_addr::IpAddr", "V4"),
        StandardVariant::IpV6 => ("net::ip_addr::IpAddr", "V6"),
    };
    Ok(path == enum_path && variant.name(sema.db).as_str() == name)
}

pub fn exhaustive_type(
    sema: &Sema<'_>,
    source: &ast::SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    let exhaustive = match ty.as_adt() {
        Some(Adt::Enum(item)) => !item.attrs(sema.db).is_non_exhaustive(),
        Some(Adt::Struct(item)) => !item.attrs(sema.db).is_non_exhaustive(),
        Some(Adt::Union(item)) => !item.attrs(sema.db).is_non_exhaustive(),
        None => true,
    };
    Ok(Answer::Holds(exhaustive))
}

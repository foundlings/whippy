//! Discriminant widths for source-written fieldless enum casts.
use ra_ap_hir::{Adt, Enum, EnumVariant, HirFileId, ModuleDef, PathResolution, Semantics, StructKind};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, EnumCastEvidence, EnumCastTarget, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

#[derive(Clone, Copy)]
pub enum Source {
    Variant,
    Value,
}

#[derive(Clone, Copy)]
enum Discriminant {
    Signed(i128),
    Unsigned(u128),
}

impl Discriminant {
    fn advance(self, count: usize) -> Result<Self, Reason> {
        let value = match self {
            Self::Signed(value) => value
                .checked_add(
                    i128::try_from(count).map_err(|_outside_i128| Reason::UnknownDiscriminant)?,
                )
                .map(Self::Signed),
            Self::Unsigned(value) => value
                .checked_add(
                    u128::try_from(count).map_err(|_outside_u128| Reason::UnknownDiscriminant)?,
                )
                .map(Self::Unsigned),
        };
        value.ok_or(Reason::UnknownDiscriminant)
    }

    fn bits(self) -> u32 {
        match self {
            Self::Signed(value) if value < 0 => 129_u32.saturating_sub((!value).leading_zeros()),
            Self::Signed(value) => 128_u32.saturating_sub(value.leading_zeros()),
            Self::Unsigned(value) => 128_u32.saturating_sub(value.leading_zeros()),
        }
    }
}

fn zero(signed: bool) -> Discriminant {
    if signed {
        Discriminant::Signed(0)
    } else {
        Discriminant::Unsigned(0)
    }
}

fn explicit(
    sema: &Sema<'_>,
    variant: EnumVariant,
    signed: bool,
) -> Result<Option<Discriminant>, Reason> {
    let syntax = sema.source(variant).ok_or(Reason::NoNode)?;
    if !matches!(syntax.file_id, HirFileId::FileId(_)) {
        return Err(Reason::NoNode);
    }
    let Some(argument) = syntax.value.const_arg() else {
        return Ok(None);
    };
    if argument
        .syntax()
        .descendants()
        .any(|node| ast::MacroCall::can_cast(node.kind()))
    {
        return Err(Reason::UnknownDiscriminant);
    }
    let raw = variant
        .eval(sema.db)
        .map_err(|_const_eval_error| Reason::UnknownDiscriminant)?;
    Ok(Some(if signed {
        Discriminant::Signed(raw)
    } else {
        Discriminant::Unsigned(u128::from_ne_bytes(raw.to_ne_bytes()))
    }))
}

fn width(
    sema: &Sema<'_>,
    variants: &[EnumVariant],
    selected: Option<EnumVariant>,
    signed: bool,
) -> Result<u32, Reason> {
    // For a known variant, only the nearest explicit predecessor matters.
    // Advance implicit values in the enum's signedness so u128 can cross i128::MAX.
    if let Some(selected) = selected {
        let index = variants
            .iter()
            .position(|variant| *variant == selected)
            .ok_or(Reason::Unresolved)?;
        let preceding = variants.get(..=index).ok_or(Reason::Unresolved)?;
        for (distance, &variant) in preceding.iter().rev().enumerate() {
            if let Some(value) = explicit(sema, variant, signed)? {
                return Ok(value.advance(distance)?.bits());
            }
        }
        return Ok(zero(signed).advance(index)?.bits());
    }
    let mut previous = None::<Discriminant>;
    let mut widest = 0;
    for &variant in variants {
        let value = match (explicit(sema, variant, signed)?, previous) {
            (Some(value), _) => value,
            (None, Some(value)) => value.advance(1)?,
            (None, None) => zero(signed),
        };
        widest = widest.max(value.bits());
        previous = Some(value);
    }
    Ok(widest)
}

fn fixed_width(name: &str) -> Option<u32> {
    match name {
        "i8" | "u8" => Some(8),
        "i16" | "u16" => Some(16),
        "i32" | "u32" => Some(32),
        "i64" | "u64" => Some(64),
        "i128" | "u128" => Some(128),
        _ => None,
    }
}

fn truncation(
    sema: &Sema<'_>,
    target: &ast::Expr,
    owner: Enum,
    selected: Option<EnumVariant>,
) -> Result<EnumCastEvidence, Reason> {
    let owner_source = sema.source(owner).ok_or(Reason::NoNode)?;
    if !matches!(owner_source.file_id, HirFileId::FileId(_)) {
        return Ok(EnumCastEvidence::Unsupported);
    }
    let target = sema.type_of_expr(target).ok_or(Reason::UnknownType)?;
    let Some(target) = target.original.as_builtin() else {
        return Ok(EnumCastEvidence::Unsupported);
    };
    let repr = owner
        .variant_body_ty(sema.db)
        .as_builtin()
        .ok_or(Reason::UnknownType)?;
    let target_name = target.name();
    let repr_name = repr.name();
    let target = if let Some(bits) = fixed_width(target_name.as_str()) {
        if bits == 128 || fixed_width(repr_name.as_str()).is_some_and(|width| width <= bits) {
            return Ok(EnumCastEvidence::Unsupported);
        }
        EnumCastTarget::Fixed(bits)
    } else if matches!(target_name.as_str(), "isize" | "usize")
        && fixed_width(repr_name.as_str()).is_some_and(|width| width > 32)
    {
        EnumCastTarget::PointerFromFixed
    } else {
        return Ok(EnumCastEvidence::Unsupported);
    };
    let variants = owner.variants(sema.db);
    if variants.iter().any(|variant| {
        variant.kind(sema.db) != StructKind::Unit && !variant.fields(sema.db).is_empty()
    }) {
        return Ok(EnumCastEvidence::Unsupported);
    }
    let required = width(sema, &variants, selected, repr.is_int())?;
    Ok(EnumCastEvidence::Widths { required, target })
}

pub fn of(
    sema: &Sema<'_>,
    file: &SourceFile,
    span: Span,
    source: Source,
) -> Result<Answer, Reason> {
    let cast = crate::answer::node::<ast::CastExpr>(file, span).ok_or(Reason::NoNode)?;
    let mut operand = cast.expr().ok_or(Reason::NoNode)?;
    while let ast::Expr::ParenExpr(paren) = operand {
        operand = paren.expr().ok_or(Reason::NoNode)?;
    }
    let variant = if let ast::Expr::PathExpr(path) = &operand
        && let Some(PathResolution::Def(ModuleDef::EnumVariant(variant))) =
            sema.resolve_path(&path.path().ok_or(Reason::NoNode)?)
    {
        Some(variant)
    } else {
        None
    };
    let owner = match (source, variant) {
        (Source::Variant, Some(variant)) => variant.parent_enum(sema.db),
        (Source::Value, None) => {
            let info = sema.type_of_expr(&operand).ok_or(Reason::UnknownType)?;
            let Some(Adt::Enum(owner)) = info.original.as_adt() else {
                return Ok(Answer::EnumCast(EnumCastEvidence::Unsupported));
            };
            owner
        },
        (Source::Variant, None) | (Source::Value, Some(_)) => {
            return Ok(Answer::EnumCast(EnumCastEvidence::Unsupported));
        },
    };
    truncation(sema, &cast.into(), owner, variant).map(Answer::EnumCast)
}

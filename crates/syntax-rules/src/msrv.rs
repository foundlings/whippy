//! Written version overrides. Package and workspace versions are external.
use ra_ap_syntax::{
    AstNode, AstToken,
    ast::{self, HasAttrs},
};
use crate::spelling;

#[derive(Clone, Copy)]
pub(crate) enum Msrv {
    Unspecified,
    Explicit(u32, u32),
}

pub(crate) fn local(owner: &impl HasAttrs) -> Option<Msrv> {
    let mut versions = owner
        .attrs()
        .filter_map(|attr| attr.meta())
        .filter(|meta| {
            meta.path()
                .is_some_and(|path| spelling(path.syntax(), &["clippy", "::", "msrv"]))
        });
    let Some(first) = versions.next() else {
        return Some(Msrv::Unspecified);
    };
    let ast::Meta::KeyValueMeta(meta) = first else {
        return None;
    };
    if versions.next().is_some() {
        return None;
    }
    let ast::Expr::Literal(literal) = meta.expr()? else {
        return None;
    };
    let ast::LiteralKind::String(text) = literal.kind() else {
        return None;
    };
    let value = text.text().strip_prefix('"')?.strip_suffix('"')?;
    let (major, minor) = parse(value)?;
    Some(Msrv::Explicit(major, minor))
}

pub(crate) fn parse(value: &str) -> Option<(u32, u32)> {
    let mut parts = value.split('.');
    let number = |part: &str| {
        if part.is_empty() || (part.len() > 1 && part.starts_with('0')) {
            return None;
        }
        part.chars().try_fold(0_u32, |acc, digit| {
            acc.checked_mul(10)?.checked_add(digit.to_digit(10)?)
        })
    };
    let version = (number(parts.next()?)?, number(parts.next()?)?);
    if let Some(patch) = parts.next() {
        number(patch)?;
    }
    parts.next().is_none().then_some(version)
}

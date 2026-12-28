//! Written version overrides. Package and workspace versions are external.
use ra_ap_syntax::{
    AstNode, AstToken,
    ast::{self, HasAttrs},
};
use crate::spelling;

pub(crate) enum Msrv {
    Unspecified,
    Explicit(u32, u32),
}

pub(crate) fn local(function: &ast::Fn) -> Option<Msrv> {
    explicit(function.attrs())
}

pub(crate) fn supports_expect(attr: &ast::Attr) -> bool {
    for owner in attr.syntax().ancestors().skip(1) {
        match explicit(owner.children().filter_map(ast::Attr::cast)) {
            Some(Msrv::Unspecified) => {},
            Some(Msrv::Explicit(major, minor)) => return (major, minor) >= (1, 81),
            None => return false,
        }
    }
    true
}

fn explicit(attrs: impl Iterator<Item = ast::Attr>) -> Option<Msrv> {
    let mut versions = attrs.filter_map(|attr| attr.meta()).filter(|meta| {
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
    let mut parts = value.split('.');
    let number = |part: &str| {
        if part.is_empty() || (part.len() > 1 && part.starts_with('0')) {
            return None;
        }
        part.chars().try_fold(0_u32, |acc, digit| {
            acc.checked_mul(10)?.checked_add(digit.to_digit(10)?)
        })
    };
    let version = Msrv::Explicit(number(parts.next()?)?, number(parts.next()?)?);
    if let Some(patch) = parts.next() {
        number(patch)?;
    }
    parts.next().is_none().then_some(version)
}

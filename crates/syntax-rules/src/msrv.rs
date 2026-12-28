//! Written Clippy version overrides in source scopes.
use ra_ap_syntax::{
    AstNode, AstToken, SyntaxNode,
    ast::{self, HasAttrs},
};
use crate::spelling;

pub(crate) enum Msrv {
    Unspecified,
    Explicit(u32, u32),
}

pub(crate) fn local(function: &ast::Fn) -> Option<Msrv> {
    version(function.attrs())
}

/// Check the nearest written MSRV in this file. Inner attributes belong to the
/// body or item list that owns them, and therefore precede outer attributes.
#[must_use]
pub fn supports_at(node: &SyntaxNode, minimum: (u32, u32)) -> bool {
    for owner in node.ancestors().filter_map(ast::AnyHasAttrs::cast) {
        match version(owner.attrs()) {
            Some(Msrv::Unspecified) => {},
            Some(Msrv::Explicit(major, minor)) => return (major, minor) >= minimum,
            None => return false,
        }
    }
    true
}

fn version(attributes: impl Iterator<Item = ast::Attr>) -> Option<Msrv> {
    let mut versions = attributes.filter_map(|attr| attr.meta()).filter(|meta| {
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

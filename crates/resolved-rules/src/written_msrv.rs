//! Minimum Rust versions on written items. Keep ambiguous overrides quiet.
use ra_ap_syntax::{
    AstNode, AstToken, SyntaxNode,
    ast::{self, HasAttrs},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Msrv {
    Explicit(u32, u32),
    Unspecified,
}

pub(crate) fn supports_at(node: &SyntaxNode, minimum: (u32, u32)) -> bool {
    match inherited(node) {
        Some(Msrv::Explicit(major, minor)) => (major, minor) >= minimum,
        Some(Msrv::Unspecified) => true,
        None => false,
    }
}

pub(crate) fn inherited(node: &SyntaxNode) -> Option<Msrv> {
    match lookup(node)? {
        Written::Version(major, minor, _) => Some(Msrv::Explicit(major, minor)),
        Written::Unspecified => Some(Msrv::Unspecified),
    }
}

pub(crate) enum Written {
    Version(u32, u32, u32),
    Unspecified,
}

pub(crate) fn lookup(node: &SyntaxNode) -> Option<Written> {
    for owner in node.ancestors().filter_map(ast::AnyHasAttrs::cast) {
        let mut versions = owner.attrs().filter_map(|attr| attr.meta()).filter(|meta| {
            meta.path().is_some_and(|path| {
                path.segment()
                    .and_then(|s| s.name_ref())
                    .is_some_and(|name| name.text() == "msrv")
                    && path
                        .qualifier()
                        .and_then(|p| p.as_single_name_ref())
                        .is_some_and(|name| name.text() == "clippy")
            })
        });
        let Some(meta) = versions.next() else {
            continue;
        };
        if versions.next().is_some() {
            return None;
        }
        let ast::Meta::KeyValueMeta(meta) = meta else {
            return None;
        };
        let Some(ast::Expr::Literal(value)) = meta.expr() else {
            return None;
        };
        let ast::LiteralKind::String(text) = value.kind() else {
            return None;
        };
        return text
            .text()
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .and_then(parse_version)
            .map(|(major, minor, patch)| Written::Version(major, minor, patch));
    }
    Some(Written::Unspecified)
}

pub(crate) fn parse(text: &str) -> Option<(u32, u32)> {
    parse_version(text).map(|(major, minor, _)| (major, minor))
}

fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    let number = |s: &str| {
        if s.is_empty() || (s.len() > 1 && s.starts_with('0')) {
            return None;
        }
        s.chars().try_fold(0u32, |acc, digit| {
            acc.checked_mul(10)?.checked_add(digit.to_digit(10)?)
        })
    };
    let mut parts = text.split('.');
    let major = number(parts.next()?)?;
    let minor = number(parts.next()?)?;
    let patch = match parts.next() {
        Some(value) => number(value)?,
        None => 0,
    };
    parts.next().is_none().then_some((major, minor, patch))
}

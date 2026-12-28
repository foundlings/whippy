use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs},
};

use whippy_evidence::Reason;

/// The nearest written Clippy version override, if it is a numeric Rust version.
pub fn supports(node: &SyntaxNode, minimum: (u16, u16, u16)) -> Result<bool, Reason> {
    for meta in node
        .ancestors()
        .filter_map(ast::Fn::cast)
        .flat_map(|function| function.attrs())
        .filter_map(|attribute| attribute.meta())
    {
        let Some(path) = meta.path() else { continue };
        if !path
            .segment()
            .and_then(|segment| segment.name_ref())
            .is_some_and(|name| name.text() == "msrv")
            || !path
                .qualifier()
                .and_then(|path| path.as_single_name_ref())
                .is_some_and(|name| name.text() == "clippy")
        {
            continue;
        }
        let ast::Meta::KeyValueMeta(meta) = meta else {
            return Err(Reason::InvalidLiteral);
        };
        let ast::Expr::Literal(literal) = meta.expr().ok_or(Reason::NoNode)? else {
            return Err(Reason::InvalidLiteral);
        };
        let ast::LiteralKind::String(version) = literal.kind() else {
            return Err(Reason::InvalidLiteral);
        };
        let version = version.value().map_err(|_escape| Reason::InvalidLiteral)?;
        let mut parts = version.split('.');
        let part = |value: &str| {
            value
                .parse::<u16>()
                .map_err(|_number| Reason::InvalidLiteral)
        };
        let major = part(parts.next().ok_or(Reason::InvalidLiteral)?)?;
        let minor = part(parts.next().ok_or(Reason::InvalidLiteral)?)?;
        let patch = parts.next().map(part).transpose()?.unwrap_or(0);
        return parts
            .next()
            .is_none()
            .then_some((major, minor, patch) >= minimum)
            .ok_or(Reason::InvalidLiteral);
    }
    Ok(true)
}

//! Stability metadata for resolved standard library methods.
use ra_ap_hir::HasSource;
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasAttrs as _};
use whippy_evidence::Reason;

use crate::extraction::Sema;

/// Resolve a method and return its written definition only when it belongs to the sysroot.
pub(crate) fn definition(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
) -> Result<Option<SyntaxNode>, Reason> {
    let Some(function) = sema.resolve_method_call(call) else {
        return Err(Reason::Unresolved);
    };
    if !function.module(sema.db).krate(sema.db).is_builtin(sema.db) {
        return Ok(None);
    }
    let source = function.source(sema.db).ok_or(Reason::NoNode)?;
    Ok(Some(source.value.syntax().clone()))
}

/// Return a stable feature and version pair from the resolved function definition.
pub(crate) fn stability(
    node: &SyntaxNode,
    needs_const: bool,
) -> Result<Option<(String, String)>, Reason> {
    let function = ast::Fn::cast(node.clone()).ok_or(Reason::NoNode)?;
    let selected = if needs_const {
        match find_attribute(&function, "rustc_const_stable")? {
            Some(stability) => Some(stability),
            None => find_attribute(&function, "rustc_stable")?,
        }
    } else {
        find_attribute(&function, "rustc_stable")?
    };
    Ok(selected)
}

fn find_attribute(
    function: &ast::Fn,
    wanted: &str,
) -> Result<Option<(String, String)>, Reason> {
    for attribute in function.attrs() {
        if attribute.simple_name().as_deref() != Some(wanted) {
            continue;
        }
        let meta = attribute.meta().ok_or(Reason::NoNode)?;
        let ast::Meta::TokenTreeMeta(meta) = meta else {
            return Err(Reason::InvalidLiteral);
        };
        let tree = meta.token_tree().ok_or(Reason::NoNode)?;
        let tokens = tree
            .syntax()
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .collect::<Vec<_>>();
        let mut feature = None;
        let mut since = None;
        for window in tokens.windows(3) {
            if window[1].kind() != ra_ap_syntax::SyntaxKind::EQ {
                continue;
            }
            let key = window[0].text();
            let Some(value) = ast::String::cast(window[2].clone()) else {
                continue;
            };
            let value = value.value().map_err(|_escape| Reason::InvalidLiteral)?;
            match key {
                "feature" => feature = Some(value),
                "since" => since = Some(value),
                _ => {},
            }
        }
        return match (feature, since) {
            (Some(feature), Some(since)) => Ok(Some((feature, since))),
            _ => Err(Reason::InvalidLiteral),
        };
    }
    Ok(None)
}

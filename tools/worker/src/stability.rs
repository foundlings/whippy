//! Read stability from the definition selected in the current sysroot.
use crate::extraction::Sema;
use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxNode,
    ast::{self, HasAttrs},
};
use whippy_evidence::{Answer, Reason, Span, StableSince};

fn const_context(node: &SyntaxNode) -> bool {
    for ancestor in node.ancestors() {
        if let Some(function) = ast::Fn::cast(ancestor.clone()) {
            return function.const_token().is_some();
        }
        if ast::Const::can_cast(ancestor.kind())
            || ast::Static::can_cast(ancestor.kind())
            || ast::BlockExpr::cast(ancestor).is_some_and(|block| block.const_token().is_some())
        {
            return true;
        }
    }
    false
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    if let Some(call) = crate::answer::node::<ast::MacroCall>(source, span) {
        let mut uses = Vec::new();
        let const_call = const_context(call.syntax());
        for (range, definition) in crate::stable_macro::definitions(sema, &call)? {
            if let Some(version) = availability(source, &definition, const_call)? {
                uses.push((range, version));
            }
        }
        return Ok(Answer::MacroStability(uses));
    }
    let (definition, const_call) =
        if let Some(call) = crate::answer::node::<ast::MethodCallExpr>(source, span) {
            (
                crate::stable_method::definition(sema, &call)?,
                const_context(call.syntax()),
            )
        } else {
            let path = crate::answer::node::<ast::Path>(source, span).ok_or(Reason::NoNode)?;
            let called = path
                .syntax()
                .parent()
                .and_then(ast::PathExpr::cast)
                .and_then(|expr| expr.syntax().parent())
                .is_some_and(|parent| ast::CallExpr::can_cast(parent.kind()));
            let const_call = called && const_context(path.syntax());
            let definition = if const_call {
                crate::stable_path::const_callee(sema, &path)?
            } else {
                crate::stable_path::definition(sema, &path)?
            };
            (definition, const_call)
        };
    let Some(definition) = definition else {
        return Ok(Answer::StableSince(None));
    };
    Ok(Answer::StableSince(availability(
        source,
        &definition,
        const_call,
    )?))
}

fn availability(
    source: &SourceFile,
    definition: &SyntaxNode,
    const_call: bool,
) -> Result<Option<StableSince>, Reason> {
    let Some((feature, since)) = crate::stable_method::stability(definition, const_call)? else {
        return Ok(None);
    };
    if source.attrs().any(|attr| {
        attr.simple_name().as_deref() == Some("feature")
            && attr
                .meta()
                .and_then(|meta| match meta {
                    ast::Meta::TokenTreeMeta(tree) => tree.token_tree(),
                    _ => None,
                })
                .is_some_and(|tree| {
                    tree.syntax().children_with_tokens().any(|token| {
                        token
                            .as_token()
                            .is_some_and(|token| token.text() == feature.as_str())
                    })
                })
    }) {
        return Ok(None);
    }
    let mut parts = since.split('.');
    let mut number = || {
        parts
            .next()
            .ok_or(Reason::Unresolved)?
            .parse::<u32>()
            .map_err(|_| Reason::Unresolved)
    };
    let version = StableSince {
        major: number()?,
        minor: number()?,
        patch: number()?,
        const_call,
    };
    if parts.next().is_some() {
        return Err(Reason::Unresolved);
    }
    Ok(Some(version))
}

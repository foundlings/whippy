use super::{Action, Level, Target};
use ra_ap_syntax::{AstNode, AstToken, SyntaxKind, SyntaxToken, TextRange, ast};

pub(super) fn extract(meta: &ast::Meta) -> Option<Result<Vec<Target>, TextRange>> {
    let action = match meta.simple_name()?.as_str() {
        "warn" => Action::Set(Level::Warn),
        "allow" => Action::Set(Level::Allow),
        "deny" => Action::Set(Level::Deny),
        "forbid" => Action::Set(Level::Forbid),
        "expect" => Action::Expect,
        _ => return None,
    };
    let range = meta.syntax().text_range();
    Some(
        meta.as_simple_call()
            .ok_or(range)
            .and_then(|(_, tree)| parse(&tree, action, range)),
    )
}

fn parse(
    tree: &ast::TokenTree,
    action: Action,
    range: TextRange,
) -> Result<Vec<Target>, TextRange> {
    let mut targets: Vec<Target> = Vec::new();
    let mut args = ast::TokenTreeChildren::new(tree).peekable();
    while args.peek().is_some() {
        let mut arg = Vec::new();
        for element in args.by_ref() {
            let token = element.into_token().ok_or(range)?;
            if token.text() == "," {
                break;
            }
            arg.push(token);
        }
        match arg.as_slice() {
            [key, eq, value]
                if key.text() == "reason" && eq.text() == "=" && args.peek().is_none() =>
            {
                let literal = ast::String::cast(value.clone()).ok_or(range)?;
                let reason = literal.value().map_err(|_escape| value.text_range())?;
                for target in &mut targets {
                    target.reason = Some(reason.to_string());
                }
            },
            tokens => {
                let (name, range) = name(tokens).ok_or(range)?;
                targets.push(Target {
                    action,
                    name,
                    range,
                    reason: None,
                });
            },
        }
    }
    Ok(targets)
}

fn name(tokens: &[SyntaxToken]) -> Option<(String, TextRange)> {
    let first = tokens.first()?;
    let last = tokens.last()?;
    if first.kind() != SyntaxKind::IDENT || last.kind() != SyntaxKind::IDENT {
        return None;
    }
    let name = match tokens {
        [lint] => lint.text().to_owned(),
        [tool, a, b, lint] if a.text() == ":" && b.text() == ":" => {
            format!("{}::{}", tool.text(), lint.text())
        },
        [tool, sep, lint] if sep.text() == "::" => format!("{}::{}", tool.text(), lint.text()),
        _ => return None,
    };
    Some((name, first.text_range().cover(last.text_range())))
}

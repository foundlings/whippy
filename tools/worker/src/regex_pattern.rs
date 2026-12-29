use ra_ap_hir::{ModuleDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, NodeOrToken, SourceFile, SyntaxKind, TextRange, ast};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

pub(crate) fn constructor(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Expr::PathExpr(path)) = call.expr() else {
        return Ok(Answer::Holds(false));
    };
    let Some(ra_ap_hir::PathResolution::Def(ModuleDef::Function(function))) =
        path.path().and_then(|path| sema.resolve_path(&path))
    else {
        return Ok(Answer::Holds(false));
    };
    let definition = crate::definition::function_definition(sema.db, function);
    let crate_name = function
        .module(sema.db)
        .krate(sema.db)
        .display_name(sema.db)
        .map(|name| name.canonical_name().as_str().to_owned());
    let verified = crate_name.as_deref() == Some("regex")
        && matches!(definition, Definition::Method {
            owner: Owner::Inherent { origin: Origin::Dependency, path },
            name,
        } if path.rsplit("::").next() == Some("Regex") && name == "new");
    Ok(Answer::Holds(verified))
}

pub(crate) fn of(source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let range = TextRange::new(span.start.into(), span.end.into());
    let literal = source
        .syntax()
        .descendants()
        .filter_map(ast::Literal::cast)
        .find(|literal| literal.syntax().text_range() == range)
        .ok_or(Reason::NoNode)?;
    let token = literal
        .syntax()
        .children_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .find(|token| token.kind() == SyntaxKind::STRING)
        .ok_or(Reason::InvalidLiteral)?;
    let token_text = token.text();
    let pattern = if let Some(raw) = token_text.strip_prefix('r') {
        let (hashes, rest) = raw.split_once('"').ok_or(Reason::InvalidLiteral)?;
        let (body, closing) = rest.rsplit_once('"').ok_or(Reason::InvalidLiteral)?;
        if closing != hashes || !hashes.bytes().all(|byte| byte == b'#') {
            return Err(Reason::InvalidLiteral);
        }
        body
    } else {
        let body = token_text
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
            .ok_or(Reason::InvalidLiteral)?;
        if body.contains('\\') {
            return Err(Reason::InvalidLiteral);
        }
        body
    };
    if ["\\w", "\\W", "\\s", "\\S", "\\d", "\\D", "\\p", "\\P"]
        .iter()
        .any(|class| pattern.contains(class))
    {
        return Err(Reason::UnknownType);
    }
    let mut parser = regex_syntax::ParserBuilder::new().build();
    let parsed = match parser.parse(pattern) {
        Ok(_) => return Ok(Answer::Spans(Vec::new())),
        Err(error) => error,
    };
    let relative = match &parsed {
        regex_syntax::Error::Parse(error) => error.span(),
        regex_syntax::Error::Translate(_) | _ => return Err(Reason::UnknownType),
    };
    let quote_offset = token_text
        .len()
        .checked_sub(pattern.len())
        .and_then(|length| length.checked_sub(1))
        .ok_or(Reason::InvalidLiteral)?;
    let quote_offset = u32::try_from(quote_offset).map_err(|_error| Reason::InvalidLiteral)?;
    let relative_start =
        u32::try_from(relative.start.offset).map_err(|_error| Reason::InvalidLiteral)?;
    let relative_end =
        u32::try_from(relative.end.offset).map_err(|_error| Reason::InvalidLiteral)?;
    let start = span
        .start
        .checked_add(quote_offset)
        .and_then(|start| start.checked_add(relative_start))
        .ok_or(Reason::InvalidLiteral)?;
    let end = span
        .start
        .checked_add(quote_offset)
        .and_then(|start| start.checked_add(relative_end))
        .ok_or(Reason::InvalidLiteral)?;
    Ok(Answer::Spans(vec![Span { start, end }]))
}

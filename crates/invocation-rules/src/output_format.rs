//! Written format arguments, independent of the invoked macro's identity.
use ra_ap_syntax::{
    AstNode, Edition, SyntaxKind, TextRange, TextSize,
    ast::{self, IsString, LiteralKind},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Text {
    Empty,
    SingleTrailingNewline,
}

#[derive(Default)]
pub(crate) struct Output {
    pub(crate) print: Option<Text>,
    pub(crate) write: Option<Text>,
    pub(crate) literals: Option<TextRange>,
}

impl Output {
    pub(crate) fn lower(call: &ast::MacroCall, edition: Edition) -> Option<Box<Self>> {
        let tree = call.token_tree()?;
        // A plain nonempty string without line feeds, braces or escapes cannot trigger these rules.
        if !tree.syntax().children_with_tokens().any(|part| {
            part.as_token().is_some_and(|token| {
                token.kind() == SyntaxKind::STRING
                    && (token.text().contains(['{', '\n', '\\']) || token.text().contains("\"\""))
            })
        }) {
            return None;
        }
        let delimiter = tree.syntax().first_token()?.text_range();
        let last = tree.syntax().last_token()?.text_range();
        let range = tree.syntax().text_range();
        if delimiter.end() > last.start() {
            return None;
        }
        let start = delimiter.end().checked_sub(range.start())?;
        let end = last.start().checked_sub(range.start())?;
        let contents = tree.syntax().text().slice(TextRange::new(start, end));
        // Use rust-analyzer's format argument grammar for named arguments and nested expressions.
        // The temporary expression preserves the argument offsets, apart from its prefix.
        let prefix = if edition < Edition::Edition2021 {
            "builtin # format_args("
        } else {
            "k#format_args("
        };
        let parsed = ast::Expr::parse(&format!("{prefix}{contents})"), edition);
        if !parsed.errors().is_empty() {
            return None;
        }
        let ast::Expr::FormatArgsExpr(arguments) = parsed.tree() else {
            return None;
        };

        let mut result = Self {
            write: arguments
                .args()
                .next()
                .filter(|arg| arg.eq_token().is_none())
                .and_then(|arg| arg.expr())
                .and_then(string)
                .and_then(|token| decoded(&token))
                .and_then(|text| classify(&text, arguments.args().nth(1).is_none())),
            ..Self::default()
        };
        if let Some(token) = arguments.template().and_then(string)
            && let Some(value) = decoded(&token)
        {
            result.print = classify(&value, arguments.args().next().is_none());
            if let Some(range) = crate::print_literal::arguments(&value, token.is_raw(), &arguments)
            {
                let to_source = |position: TextSize| {
                    position
                        .checked_sub(TextSize::of(prefix))?
                        .checked_add(delimiter.end())
                };
                result.literals = Some(TextRange::new(
                    to_source(range.start())?,
                    to_source(range.end())?,
                ));
            }
        }
        (result.print.is_some() || result.write.is_some() || result.literals.is_some())
            .then(|| Box::new(result))
    }
}

fn string(expression: ast::Expr) -> Option<ast::String> {
    let ast::Expr::Literal(literal) = expression else {
        return None;
    };
    let LiteralKind::String(token) = literal.kind() else {
        return None;
    };
    Some(token)
}

fn decoded(token: &ast::String) -> Option<String> {
    // The compiler normalizes physical line endings before lexing the literal.
    let source = token.text_without_quotes().replace("\r\n", "\n");
    if token.is_raw() {
        return Some(source);
    }

    // Collect decoded characters directly to account for continuation-only strings.
    let mut decoded = String::new();
    let mut malformed = false;
    token.unescape(&source, |_, character| match character {
        Ok(character) => decoded.push(character),
        Err(_) => malformed = true,
    });
    (!malformed).then_some(decoded)
}

fn classify(value: &str, no_arguments: bool) -> Option<Text> {
    if no_arguments && value.is_empty() {
        Some(Text::Empty)
    } else if value
        .strip_suffix('\n')
        .is_some_and(|prefix| !prefix.contains(['\n', '\r']))
    {
        Some(Text::SingleTrailingNewline)
    } else {
        None
    }
}

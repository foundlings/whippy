//! Written literals in the arguments of resolved standard formatting macros.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, SyntaxToken, TextRange, ast, NodeOrToken, T};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Span, Want};
use whippy_syntax_rules::{
    invisible_characters, needless_raw_string_hashes, needless_raw_strings, non_ascii_literal,
    octal_escapes,
};

pub(crate) struct FormatLiterals {
    pub(crate) range: TextRange,
    pub(crate) name: &'static str,
    pub(crate) candidates: Vec<Candidate>,
    pub(crate) hashes: Vec<needless_raw_string_hashes::Hashes>,
}

const FORMATTING: &[&str] = &[
    "eprint",
    "eprintln",
    "format",
    "format_args",
    "print",
    "println",
];

impl FormatLiterals {
    pub(crate) fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MacroCall::cast(node.clone())?;
        let name = call.path()?.segment()?.name_ref()?;
        let name = FORMATTING
            .iter()
            .copied()
            .find(|candidate| *candidate == name.text())?;
        let tree = call.token_tree()?;
        let mut result = Self {
            range: node.text_range(),
            name,
            candidates: Vec::new(),
            hashes: Vec::new(),
        };
        let mut arguments = tree
            .syntax()
            .children_with_tokens()
            .filter(|part| !part.kind().is_trivia())
            .skip(1)
            .peekable();
        let format = arguments.next()?.into_token()?;
        if format.kind() != SyntaxKind::STRING
            || !arguments
                .peek()
                .is_some_and(|next| matches!(next.kind(), T![,] | T![')'] | T![']'] | T!['}']))
        {
            return None;
        }
        result.literal(&format);
        while let Some(separator) = arguments.next() {
            if separator.kind() != T![,] {
                continue;
            }
            let Some(mut value) = arguments.next() else {
                break;
            };
            // A named formatting argument supplies the expression after `=`.
            if value.kind() == SyntaxKind::IDENT
                && arguments.next_if(|part| part.kind() == T![=]).is_some()
                && let Some(named) = arguments.next()
            {
                value = named;
            }
            if let Some(literal) = initial_literal(value) {
                result.literal(&literal);
                octal_escapes::check(&literal, &mut result.candidates);
            }
        }
        (!result.candidates.is_empty() || !result.hashes.is_empty()).then_some(result)
    }

    fn literal(&mut self, token: &SyntaxToken) {
        self.candidates.extend(invisible_characters::check(token));
        self.candidates.extend(non_ascii_literal::check(token));
        self.candidates
            .extend(whippy_syntax_rules::unicode_not_nfc::check(token));
        self.candidates.extend(needless_raw_strings::check(token));
        self.hashes.extend(needless_raw_string_hashes::check(token));
    }

    pub(crate) fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::Definition,
        }
    }

    pub(crate) fn is_standard(&self, facts: &Facts) -> bool {
        let span = self.ask().span;
        let definition = facts.definition(span).or_else(|| {
            facts
                .expansion(span)?
                .sites
                .first()
                .map(|site| &site.definition)
        });
        let Some(Definition::Macro {
            origin: Origin::Builtin,
            path,
            ..
        }) = definition
        else {
            return false;
        };
        path.split_once("::").is_some_and(|(library, path)| {
            matches!(library, "std" | "core")
                && path
                    .rsplit("::")
                    .next()
                    .is_some_and(|name| FORMATTING.contains(&name))
        })
    }
}

fn initial_literal(mut value: NodeOrToken<SyntaxNode, SyntaxToken>) -> Option<SyntaxToken> {
    while let NodeOrToken::Node(node) = value {
        let tree = ast::TokenTree::cast(node)?;
        let mut children = tree
            .syntax()
            .children_with_tokens()
            .filter(|part| !part.kind().is_trivia());
        if children.next()?.kind() != T!['('] {
            return None;
        }
        value = children.next()?;
        if children.next()?.kind() != T![')'] {
            return None;
        }
    }
    value.into_token()
}

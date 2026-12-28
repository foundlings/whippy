//! Written numeric tokens, excluding attribute payloads and macro token trees.
use ra_ap_syntax::{AstNode, AstToken, SyntaxKind, SyntaxNode, TextRange, ast, ast::Radix};

pub enum NumericToken {
    Integer(ast::IntNumber),
    Float(ast::FloatNumber),
}

impl NumericToken {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if node.kind() != SyntaxKind::LITERAL
            || node
                .parent()
                .is_some_and(|parent| ast::KeyValueMeta::can_cast(parent.kind()))
        {
            return None;
        }
        node.children_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .find_map(|token| {
                if token.kind() == SyntaxKind::INT_NUMBER {
                    ast::IntNumber::cast(token).map(Self::Integer)
                } else if token.kind() == SyntaxKind::FLOAT_NUMBER {
                    ast::FloatNumber::cast(token).map(Self::Float)
                } else {
                    None
                }
            })
    }

    #[must_use]
    pub fn spelling(&self) -> NumericLiteral<'_> {
        match self {
            Self::Integer(token) => {
                let (_, digits, suffix) = token.split_into_parts();
                let radix = token.radix();
                // A decimal token can have a float suffix without a dot or exponent.
                let spelling = if radix == Radix::Decimal
                    && matches!(suffix, "f16" | "f32" | "f64" | "f128")
                {
                    Spelling::Float {
                        mantissa: digits,
                        exponent: None,
                    }
                } else {
                    Spelling::Integer { radix, digits }
                };
                NumericLiteral {
                    spelling,
                    suffix,
                    range: token.syntax().text_range(),
                }
            },
            Self::Float(token) => {
                let (digits, suffix) = token.split_into_parts();
                let (mantissa, exponent) = match digits.split_once(['e', 'E']) {
                    Some((mantissa, exponent)) => (mantissa, Some(exponent)),
                    None => (digits, None),
                };
                NumericLiteral {
                    spelling: Spelling::Float { mantissa, exponent },
                    suffix,
                    range: token.syntax().text_range(),
                }
            },
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Spelling<'a> {
    Integer {
        radix: Radix,
        digits: &'a str,
    },
    Float {
        mantissa: &'a str,
        exponent: Option<&'a str>,
    },
}

pub struct NumericLiteral<'a> {
    pub(crate) spelling: Spelling<'a>,
    pub(crate) suffix: &'a str,
    pub(crate) range: TextRange,
}

impl NumericLiteral<'_> {
    pub(crate) fn has_type_suffix(&self) -> bool {
        match self.spelling {
            Spelling::Integer { .. } => matches!(
                self.suffix,
                "i8" | "i16"
                    | "i32"
                    | "i64"
                    | "i128"
                    | "isize"
                    | "u8"
                    | "u16"
                    | "u32"
                    | "u64"
                    | "u128"
                    | "usize"
            ),
            Spelling::Float { .. } => matches!(self.suffix, "f16" | "f32" | "f64" | "f128"),
        }
    }

    pub(crate) fn before_suffix(&self) -> &str {
        match self.spelling {
            Spelling::Integer { digits, .. } => digits,
            Spelling::Float { mantissa, exponent } => exponent.unwrap_or(mantissa),
        }
    }

    pub(crate) fn without_suffix_separator<'a>(&self, digits: &'a str) -> &'a str {
        if self.suffix.is_empty() {
            digits
        } else {
            digits.strip_suffix('_').unwrap_or(digits)
        }
    }
}

#[cfg(test)]
pub(crate) fn checked_tokens(
    source: &str,
    mut check: impl FnMut(&NumericLiteral<'_>) -> Option<whippy_candidate::Candidate>,
) -> Vec<String> {
    use ra_ap_syntax::{Edition, SourceFile};

    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    tree.syntax()
        .descendants()
        .filter_map(|node| NumericToken::lower(&node))
        .filter_map(|token| check(&token.spelling()))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect()
}

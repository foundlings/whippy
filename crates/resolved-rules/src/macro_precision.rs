//! Excessive precision in directly written standard macro arguments.
use crate::float_literal::{Precision, Rounded, Spelling};
use crate::{SourceEdit, ask, excessive_precision};
use ra_ap_syntax::{AstToken, AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};

pub use excessive_precision::LINT;

pub struct Site {
    pub range: TextRange,
    single: Option<String>,
    double: Option<String>,
    question: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(
        node: &SyntaxNode,
        errors: &mut Vec<(TextRange, whippy_evidence::Reason)>,
    ) -> Vec<Self> {
        let Some(call) = ast::MacroCall::cast(node.clone()) else {
            return Vec::new();
        };
        let Some(path) = call.path() else {
            return Vec::new();
        };
        let Some(name) = path
            .segments()
            .last()
            .and_then(|segment| segment.name_ref())
        else {
            return Vec::new();
        };
        if !matches!(name.text(), "vec" | "println") {
            return Vec::new();
        }
        let macro_name = name.text().to_owned();
        let Some(tree) = call.token_tree() else {
            return Vec::new();
        };
        let tokens: Vec<_> = tree
            .syntax()
            .children_with_tokens()
            .filter(|child| !child.kind().is_trivia())
            .collect();
        let [_, args @ .., _] = tokens.as_slice() else {
            return Vec::new();
        };
        let mut parts = args.split(|t| t.kind() == ra_ap_syntax::SyntaxKind::COMMA);
        if macro_name == "println"
            && !matches!(parts.next(), Some([template]) if template.kind()==ra_ap_syntax::SyntaxKind::STRING && template.to_string().contains(":?"))
        {
            return Vec::new();
        }
        parts
            .filter_map(|arg| {
                let [token] = arg else { return None };
                let number = ast::FloatNumber::cast(token.as_token()?.clone())?;
                let (text, suffix) = number.split_into_parts();
                if !suffix.is_empty() || text.bytes().any(|byte| matches!(byte, b'e' | b'E')) {
                    return None;
                }
                let range = number.syntax().text_range();
                let normalized = text.replace('_', "");
                let spelling = Spelling::new(&normalized);
                let suggestion = |precision| -> Result<_, std::num::ParseFloatError> {
                    let Some(value) = Rounded::read(&spelling, precision)? else {
                        return Ok(None);
                    };
                    if !excessive_precision::check(&spelling, &value, precision) {
                        return Ok(None);
                    }
                    let (Rounded::Integral(shortest) | Rounded::Fractional(shortest)) = value;
                    Ok(Some(group_digits(&shortest)))
                };
                let (Ok(single), Ok(double)) =
                    (suggestion(Precision::Single), suggestion(Precision::Double))
                else {
                    errors.push((range, whippy_evidence::Reason::InvalidLiteral));
                    return None;
                };
                if single.is_none() && double.is_none() {
                    return None;
                }
                Some(Self {
                    range,
                    single,
                    double,
                    question: ask(call.syntax().text_range(), Want::MacroFloatWidth),
                })
            })
            .collect()
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, Vec<SourceEdit>)> {
        let whippy_evidence::Answer::Type(Type::Float(width)) =
            facts.answer(self.question.span, self.question.want)?
        else {
            return None;
        };
        let replacement = match width.as_str() {
            "f32" => self.single.as_ref()?,
            "f64" => self.double.as_ref()?,
            _ => return None,
        };
        Some((
            excessive_precision::candidate(self.range),
            vec![SourceEdit {
                range: self.range,
                replacement: replacement.clone(),
            }],
        ))
    }
}

fn group_digits(text: &str) -> String {
    let Some((whole, fraction)) = text.split_once('.') else {
        return text.to_owned();
    };
    let mut grouped = String::from(whole);
    grouped.push('.');
    for (index, character) in fraction.chars().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push('_');
        }
        grouped.push(character);
    }

    grouped
}

#[cfg(test)]
#[path = "tests/macro_precision.rs"]
mod tests;

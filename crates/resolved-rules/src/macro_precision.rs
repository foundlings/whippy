//! Excessive precision in directly written standard macro arguments.
use crate::float_literal::{Precision, Rounded, Spelling};
use crate::{SourceEdit, ask, excessive_precision};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};

pub use excessive_precision::LINT;

pub struct Site {
    pub range: TextRange,
    spelling: String,
    question: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Vec<Self> {
        let Some(call) = ast::MacroCall::cast(node.clone()) else {
            return Vec::new();
        };
        let Some(path) = call.path() else {
            return Vec::new();
        };
        let Some(name) = path.segments().last().and_then(|segment| segment.name_ref()) else {
            return Vec::new();
        };
        if !matches!(name.text(), "vec" | "println") {
            return Vec::new();
        }
        let macro_name = name.text().to_owned();
        let Some(tree) = call.token_tree() else {
            return Vec::new();
        };
        let Some(contents) = tree
            .syntax()
            .children_with_tokens()
            .filter(|child| !child.kind().is_trivia())
            .skip(1)
            .take_while(|child| {
                child
                    .as_token()
                    .is_none_or(|token| token.kind() != ra_ap_syntax::SyntaxKind::R_PAREN)
            })
            .map(|child| child.to_string())
            .reduce(|left, right| format!("{left} {right}"))
        else {
            return Vec::new();
        };
        let is_debug_print = macro_name == "println"
            && contents
                .split_once(',')
                .is_some_and(|(template, _)| template.contains(":?"));
        if macro_name == "println" && !is_debug_print {
            return Vec::new();
        }
        tree.syntax()
            .descendants()
            .filter_map(ast::Literal::cast)
            .filter(|literal| {
                literal.syntax().ancestors().skip(1).any(|parent| {
                    ast::MacroCall::can_cast(parent.kind())
                        && parent.text_range() == call.syntax().text_range()
                })
            })
            .filter_map(|literal| {
                let ast::LiteralKind::FloatNumber(number) = literal.kind() else {
                    return None;
                };
                let (text, suffix) = number.split_into_parts();
                if !suffix.is_empty() || text.bytes().any(|byte| matches!(byte, b'e' | b'E')) {
                    return None;
                }
                Some(Self {
                    range: number.syntax().text_range(),
                    spelling: text.to_owned(),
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
        let Type::Float(width) = facts.type_of(self.question.span)? else {
            return None;
        };
        let precision = match width.as_str() {
            "f32" => Precision::Single,
            "f64" => Precision::Double,
            _ => return None,
        };
        let spelling = Spelling::new(&self.spelling);
        let rounded = Rounded::read(&spelling, precision).ok()??;
        let replacement = match &rounded {
            Rounded::Integral(value) | Rounded::Fractional(value) => value,
        };
        excessive_precision::check(&spelling, &rounded, precision).then(|| {
            (
                excessive_precision::candidate(self.range),
                vec![SourceEdit {
                    range: self.range,
                    replacement: group_digits(replacement),
                }],
            )
        })
    }
}

fn group_digits(text: &str) -> String {
    let mantissa_end = text.find(['e', 'E']).map_or(text.len(), |index| index);
    let mantissa = &text[..mantissa_end];
    let Some((whole, fraction)) = mantissa.split_once('.') else {
        return text.to_owned();
    };
    let mut grouped = String::with_capacity(text.len() + text.len() / 3);
    let mut whole_digits = 0;
    for character in whole.chars().rev() {
        if character.is_ascii_digit() {
            if whole_digits > 0 && whole_digits % 3 == 0 {
                grouped.insert(0, '_');
            }
            whole_digits += 1;
        }
        grouped.insert(0, character);
    }
    grouped.push('.');
    for (index, character) in fraction.chars().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push('_');
        }
        grouped.push(character);
    }
    grouped.push_str(&text[mantissa_end..]);
    grouped
}

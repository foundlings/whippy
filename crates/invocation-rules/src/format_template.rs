//! References and source ranges in a written format template.
use ra_ap_syntax::{
    AstToken, TextRange, TextSize,
    ast::{self, IsString},
};
use whippy_evidence::FormattingTrait;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Use {
    Unused,
    Plain,
    Other,
}

pub(crate) enum Value {
    Argument(usize),
    Capture(TextRange),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Spec {
    Plain,
    Trait,
    Options,
    RedundantWidth,
}

pub(crate) struct Placeholder {
    pub(crate) range: TextRange,
    pub(crate) value: Value,
    pub(crate) positional: bool,
    pub(crate) format_counts: Vec<usize>,
    pub(crate) spec: Spec,
    pub(crate) formatting: Option<FormattingTrait>,
    pub(crate) pointer: bool,
}

pub(crate) struct Template {
    pub(crate) placeholders: Vec<Placeholder>,
    pub(crate) usage: Vec<Use>,
    pub(crate) literal_text: bool,
}

struct Decoded {
    text: String,
    // The original range for each byte of a decoded character.
    original: Vec<TextRange>,
}

impl Decoded {
    fn new(token: &ast::String) -> Option<Self> {
        let mut text = String::new();
        let mut original = Vec::new();
        let mut valid = true;
        let start = token.syntax().text_range().start();
        token.escaped_char_ranges(&mut |range, character| match (
            range.checked_add(start),
            character,
        ) {
            (Some(range), Ok(character)) => {
                text.push(character);
                original.extend(std::iter::repeat_n(range, character.len_utf8()));
            },
            (None, _) | (_, Err(_)) => valid = false,
        });
        valid.then_some(Self { text, original })
    }

    fn range(&self, start: usize, length: usize) -> Option<TextRange> {
        let first = self.original.get(start)?;
        let last = self
            .original
            .get(start.checked_add(length)?.checked_sub(1)?)?;
        Some(first.cover(*last))
    }
}

impl Template {
    pub(crate) fn parse(token: &ast::String, names: &[Option<String>]) -> Option<Self> {
        let decoded = Decoded::new(token)?;
        let mut template = Self {
            placeholders: Vec::new(),
            usage: vec![Use::Unused; names.len()],
            literal_text: false,
        };
        let mut implicit = 0usize;
        let mut text = decoded.text.as_str();
        while let Some(brace) = text.find(['{', '}']) {
            template.literal_text |= brace != 0;
            let suffix = text.get(brace..)?;
            if let Some(rest) = suffix
                .strip_prefix("{{")
                .or_else(|| suffix.strip_prefix("}}"))
            {
                template.literal_text = true;
                text = rest;
                continue;
            }
            let (field, rest) = suffix.strip_prefix('{')?.split_once('}')?;
            let (index, spec) = field.split_once(':').unwrap_or((field, ""));
            let index = index.trim_end();
            let spec = spec.trim_end();
            if field.contains('{') {
                return None;
            }
            let start = decoded.text.len().checked_sub(suffix.len())?;
            let range = decoded.range(start, field.len().checked_add(2)?)?;
            let mut format_counts = Vec::new();
            if spec.contains(".*") {
                format_counts.push(implicit);
                used(template.usage.get_mut(implicit)?, false);
                implicit = implicit.checked_add(1)?;
            }
            for (parameter, _) in spec.match_indices('$') {
                let before = spec.get(..parameter)?;
                let name = before
                    .rsplit(|character: char| !(character.is_alphanumeric() || character == '_'))
                    .next()?;
                if let Some(index) = position(name, names) {
                    used(template.usage.get_mut(index)?, false);
                    format_counts.push(index);
                }
            }
            let argument = if index.is_empty() {
                let argument = implicit;
                implicit = implicit.checked_add(1)?;
                Some(argument)
            } else {
                position(index, names)
            };
            let spec = options(spec);
            let formatting = formatting_trait(field);
            let pointer = field
                .rsplit_once(':')
                .is_some_and(|(_, spec)| spec.trim_end().ends_with('p'));
            let value = if let Some(argument) = argument {
                used(template.usage.get_mut(argument)?, spec == Spec::Plain);
                Value::Argument(argument)
            } else {
                if index.bytes().all(|byte| byte.is_ascii_digit()) {
                    return None;
                }
                Value::Capture(decoded.range(start.checked_add(1)?, index.len())?)
            };
            template.placeholders.push(Placeholder {
                range,
                value,
                positional: index.bytes().all(|byte| byte.is_ascii_digit()),
                format_counts,
                spec,
                formatting,
                pointer,
            });
            text = rest;
        }
        template.literal_text |= !text.is_empty();
        Some(template)
    }
}

fn formatting_trait(field: &str) -> Option<FormattingTrait> {
    let (_, spec) = field.split_once(':').unwrap_or((field, ""));
    if ["x?", "X?", "?"]
        .iter()
        .any(|suffix| spec.ends_with(suffix))
    {
        return Some(FormattingTrait::Debug);
    }
    if ["x", "X", "o", "b", "e", "E", "p"]
        .iter()
        .any(|suffix| spec.ends_with(suffix))
    {
        return None;
    }
    Some(FormattingTrait::Display)
}

fn position(index: &str, names: &[Option<String>]) -> Option<usize> {
    if !index.is_empty() && index.bytes().all(|byte| byte.is_ascii_digit()) {
        let index = index.bytes().try_fold(0usize, |position, digit| {
            position
                .checked_mul(10)?
                .checked_add(usize::from(digit.checked_sub(b'0')?))
        })?;
        return (index < names.len()).then_some(index);
    }
    names.iter().position(|name| name.as_deref() == Some(index))
}

fn used(slot: &mut Use, plain: bool) {
    *slot = match (*slot, plain) {
        (Use::Unused, true) => Use::Plain,
        _ => Use::Other,
    };
}

fn options(spec: &str) -> Spec {
    if spec.is_empty() {
        return Spec::Plain;
    }
    let format = ["x?", "X?", "?", "x", "X", "o", "b", "e", "E", "p"];
    let (options, kind) = format
        .iter()
        .find_map(|kind| spec.strip_suffix(kind).map(|options| (options, *kind)))
        .unwrap_or((spec, ""));
    let mut characters = options.char_indices().peekable();
    let first = characters.next();
    let alignment = |character| matches!(character, '<' | '^' | '>');
    let start = match (first, characters.peek().copied()) {
        (_, Some((_, second))) if alignment(second) => {
            characters.next();
            characters
                .peek()
                .map_or(options.len(), |(offset, _)| *offset)
        },
        (Some((_, first)), _) if alignment(first) => first.len_utf8(),
        _ => 0,
    };
    let remainder = options
        .get(start..)
        .unwrap_or("")
        .trim_start_matches(['+', '-']);
    let alternate = remainder.starts_with('#');
    let width = remainder.strip_prefix('#').unwrap_or(remainder);
    let width = width.strip_prefix('0').unwrap_or(width);
    let digits = width.bytes().take_while(u8::is_ascii_digit).count();
    let width = width
        .get(..digits)
        .zip(width.get(digits..))
        .and_then(|(digits, after)| {
            if digits.is_empty() || (!after.is_empty() && !after.starts_with('.')) {
                return None;
            }
            let mut value = 0u8;
            for digit in digits.bytes() {
                value = value
                    .saturating_mul(10)
                    .saturating_add(digit.saturating_sub(b'0'));
            }
            Some(value)
        });
    let minimum =
        matches!(kind, "e" | "E" | "p") || (alternate && matches!(kind, "x" | "X" | "o" | "b"));
    if minimum && width.is_some_and(|width| width < 4) {
        Spec::RedundantWidth
    } else if options.is_empty() && !matches!(kind, "x?" | "X?") {
        Spec::Trait
    } else {
        Spec::Options
    }
}

pub(crate) fn translated(range: TextRange, prefix: TextSize, start: TextSize) -> Option<TextRange> {
    Some(TextRange::new(
        range.start().checked_sub(prefix)?.checked_add(start)?,
        range.end().checked_sub(prefix)?.checked_add(start)?,
    ))
}

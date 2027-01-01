use ra_ap_syntax::{AstToken, AstNode, ast, ast::Radix};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::decimal_literal_representation",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

const DEFAULT_THRESHOLD: u128 = 16_384;

pub struct Site {
    pub candidate: Candidate,
    pub replacement: String,
}

#[must_use]
pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let literal = ast::Literal::cast(node.clone())?;
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    if number.radix() != Radix::Decimal {
        return None;
    }
    let value = number.value().ok()?;
    if value < DEFAULT_THRESHOLD {
        return None;
    }
    let digits = format!("{value:X}");
    if !is_mask(&digits) {
        return None;
    }
    let mut replacement = format!("0x{}", group_hex(&digits));
    let suffix = number.suffix().unwrap_or("");
    if !suffix.is_empty() {
        replacement.push('_');
        replacement.push_str(suffix);
    }
    Some(Site {
        candidate: Candidate {
            lint: &LINT,
            range: number.syntax().text_range(),
            message: "integer literal has a better hexadecimal representation",
        },
        replacement,
    })
}

fn is_mask(digits: &str) -> bool {
    let mut chars = digits.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    let rest = chars.as_str();
    if digits.len() == 1 {
        return matches!(first, '1' | '2' | '3' | '4' | '7' | '8' | 'F');
    }
    if digits.len() < 4 {
        return (matches!(first, '1' | '2' | '4' | '8') && rest.chars().all(|c| c == '0'))
            || (matches!(first, '1' | '3' | '7' | 'F') && rest.chars().all(|c| c == 'F'));
    }
    let middle = digits.get(1..digits.len() - 1).unwrap_or("");
    (matches!(first, '1' | '2' | '4' | '8') && middle.chars().all(|c| c == '0'))
        || (matches!(first, '1' | '3' | '7' | 'F') && middle.chars().all(|c| c == 'F'))
        || (matches!(first, '7' | 'F') && rest.chars().all(|c| matches!(c, '0' | 'F')))
}

fn group_hex(digits: &str) -> String {
    let first_width = match digits.len() % 4 {
        0 => 4,
        width => width,
    };
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 4);
    for (index, character) in digits.chars().enumerate() {
        if index == first_width || (index > first_width && (index - first_width) % 4 == 0) {
            grouped.push('_');
        }
        grouped.push(character);
    }
    grouped
}

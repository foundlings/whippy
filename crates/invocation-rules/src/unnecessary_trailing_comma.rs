use ra_ap_syntax::{AstNode, TextRange, TextSize, ast};
use whippy_candidate::Candidate;
use whippy_evidence::Origin;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_trailing_comma",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub(crate) fn lower(call: &ast::MacroCall) -> Option<TextRange> {
    let name = call.path()?.segment()?.name_ref()?;
    if name.text() != "println" {
        return None;
    }
    let source = call.syntax().text().to_string();
    let before_close = source.strip_suffix([')', ']', '}'])?;
    let before_comma = before_close.trim_end_matches(horizontal_space);
    let before_comma = before_comma.strip_suffix(',')?;
    let content = before_comma.trim_end_matches(horizontal_space);
    if content.ends_with('\n') {
        return None;
    }
    let range = call.syntax().text_range();
    let start = range.start().checked_add(TextSize::of(content))?;
    let end = range.end().checked_sub(TextSize::from(1_u32))?;
    Some(TextRange::new(start, end))
}

fn horizontal_space(character: char) -> bool {
    character.is_whitespace() && character != '\n'
}

pub(crate) fn check(
    range: Option<TextRange>,
    origin: Origin,
    path: &str,
) -> Option<Candidate> {
    let range = range.filter(|_| origin == Origin::Builtin && path == "std::println")?;
    Some(Candidate {
        lint: &LINT,
        range,
        message: "unnecessary trailing comma",
    })
}

#[cfg(test)]
#[path = "tests/unnecessary_trailing_comma.rs"]
mod tests;

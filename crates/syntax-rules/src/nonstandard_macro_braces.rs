use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::nonstandard_macro_braces",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let call = ast::MacroCall::cast(node.clone())?;
    let path = call.path()?;
    let name = path.segment()?.name_ref()?.text().to_string();
    let expected = match name.as_str() {
        "vec" => '[',
        "cfg_select" => '{',
        "assert_matches"
        | "debug_assert_matches"
        | "format"
        | "format_args"
        | "print"
        | "println"
        | "eprint"
        | "eprintln"
        | "write"
        | "writeln"
        | "matches" => '(',
        _ => return None,
    };
    let text = call.syntax().text().to_string();
    let bang = text.find('!')?;
    let opening = text
        .get(bang.checked_add(1)?..)?
        .trim_start()
        .chars()
        .next()?;
    (opening != expected).then_some(Candidate {
        lint: &LINT,
        range: call.syntax().text_range(),
        message: "use conventional braces for this macro",
    })
}

#[path = "tests/nonstandard_macro_braces.rs"]
#[cfg(test)]
mod tests;

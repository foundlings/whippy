use ra_ap_syntax::{NodeOrToken, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_clippy_cfg",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn check(attr: &ast::Attr) -> Option<Candidate> {
    let meta = attr.meta()?;
    if meta.simple_name().as_deref() != Some("cfg_attr") {
        return None;
    }
    let tokens = attr
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| {
            let text = token.text();
            !token.kind().is_trivia()
                && !text.starts_with(['"', '\''])
                && !(text.starts_with('r') && text.contains('"'))
        })
        .fold(String::new(), |mut source, token| {
            source.push_str(token.text());
            source
        });
    let cfg = tokens.contains("cfg_attr(clippy,");
    let lint_level = ["allow(", "warn(", "deny(", "forbid("].iter().any(|level| tokens.contains(level));
    let clippy_lint = tokens.contains("clippy::");
    if !(cfg && lint_level && clippy_lint) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: attr.syntax().text_range(),
        message: "no need to put clippy lints behind a `clippy` cfg",
    })
}

#[cfg(test)]
#[path = "tests/unnecessary_clippy_cfg.rs"]
mod tests;

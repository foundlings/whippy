use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::ast;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_clippy_cfg",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn check(attr: &ast::Attr) -> Option<Candidate> {
    check_all(attr).into_iter().next()
}

#[must_use]
pub fn check_all(attr: &ast::Attr) -> Vec<Candidate> {
    let Some(ast::Meta::CfgAttrMeta(cfg_attr)) = attr.meta() else {
        return Vec::new();
    };
    let Some(ast::CfgPredicate::CfgAtom(atom)) = cfg_attr.cfg_predicate() else {
        return Vec::new();
    };
    if atom.syntax().text().to_string() != "clippy" {
        return Vec::new();
    }
    let mut candidates = Vec::new();
    for payload in cfg_attr.metas() {
        let ast::Meta::TokenTreeMeta(level_call) = payload else {
            continue;
        };
        let Some(level_name) = level_call
            .path()
            .and_then(|path| path.segment())
            .and_then(|segment| segment.name_ref())
            .map(|name| name.text().to_owned())
        else {
            continue;
        };
        if !matches!(level_name.as_str(), "allow" | "warn" | "deny" | "forbid") {
            continue;
        }
        let Some(arguments) = level_call.token_tree() else {
            continue;
        };
        let parts: Vec<_> = crate::attribute_arguments::split(&arguments).collect();
        let spans: Vec<_> = parts
            .iter()
            .filter_map(|argument| {
                let tokens: Vec<_> = argument
                    .iter()
                    .filter_map(|piece| piece.as_token())
                    .filter(|token| !token.kind().is_trivia())
                    .collect();
                let (first, last) = match tokens.as_slice() {
                    [namespace, separator, lint]
                        if namespace.text() == "clippy" && separator.text() == "::" =>
                    {
                        (*namespace, *lint)
                    },
                    [namespace, first_colon, second_colon, lint]
                        if namespace.text() == "clippy"
                            && first_colon.text() == ":"
                            && second_colon.text() == ":" =>
                    {
                        (*namespace, *lint)
                    },
                    _ => return None,
                };
                Some(first.text_range().cover(last.text_range()))
            })
            .collect();
        if spans.is_empty() {
            continue;
        }
        let ranges = if parts.len() == spans.len() {
            vec![attr.syntax().text_range()]
        } else {
            spans
        };
        candidates.extend(ranges.into_iter().map(|range| Candidate {
            lint: &LINT,
            range,
            message: "no need to put clippy lints behind a `clippy` cfg",
        }));
    }
    candidates
}

#[cfg(test)]
#[path = "tests/unnecessary_clippy_cfg.rs"]
mod tests;

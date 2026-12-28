use ra_ap_syntax::{AstNode, AstToken, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::deprecated_clippy_cfg_attr",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub fn check(meta: &ast::Meta, candidates: &mut Vec<Candidate>) {
    let predicate = match meta {
        ast::Meta::CfgMeta(cfg) => cfg.cfg_predicate(),
        ast::Meta::CfgAttrMeta(cfg) => cfg.cfg_predicate(),
        ast::Meta::PathMeta(_)
        | ast::Meta::TokenTreeMeta(_)
        | ast::Meta::KeyValueMeta(_)
        | ast::Meta::UnsafeMeta(_) => return,
    };
    let Some(predicate) = predicate else {
        return;
    };
    for atom in predicate
        .syntax()
        .descendants()
        .filter_map(ast::CfgAtom::cast)
    {
        if atom
            .ident_token()
            .is_some_and(|name| name.text() == "feature")
            && atom
                .string_token()
                .and_then(ast::String::cast)
                .is_some_and(|string| string.value().is_ok_and(|value| value == "cargo-clippy"))
        {
            candidates.push(Candidate {
                lint: &LINT,
                range: atom.syntax().text_range(),
                message: "`feature = \"cargo-clippy\"` was replaced by `clippy`",
            });
        }
    }
}

#[cfg(test)]
#[path = "tests/deprecated_clippy_cfg_attr.rs"]
mod tests;

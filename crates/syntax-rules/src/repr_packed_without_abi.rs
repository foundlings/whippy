use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, NodeOrToken, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::repr_packed_without_abi",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn check(owner: &SyntaxNode) -> Option<Candidate> {
    if !matches!(owner.kind(), SyntaxKind::STRUCT | SyntaxKind::UNION) {
        return None;
    }
    let mut packed = false;
    for attr in owner.children().filter_map(ast::Attr::cast) {
        if let Some(ast::Meta::CfgAttrMeta(_)) = attr.meta()
            && attr
                .skip_cfg_attrs()
                .iter()
                .any(|meta| meta.simple_name().is_some_and(|name| name == "repr"))
        {
            return None;
        }
        let Some((name, args)) = attr.as_simple_call() else {
            continue;
        };
        if name != "repr" {
            continue;
        }
        for arg in crate::attribute_arguments::split(&args) {
            match arg.as_slice() {
                [NodeOrToken::Token(abi)] if matches!(abi.text(), "C" | "Rust") => return None,
                [NodeOrToken::Token(repr)] | [NodeOrToken::Token(repr), NodeOrToken::Node(_)]
                    if repr.text() == "packed" =>
                {
                    packed = true;
                },
                _ => {},
            }
        }
    }
    if !packed || !crate::msrv::supports_at(owner, (1, 74)) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(owner)?,
        message: "item uses `packed` representation without ABI-qualification",
    })
}

#[cfg(test)]
#[path = "tests/repr_packed_without_abi.rs"]
mod tests;

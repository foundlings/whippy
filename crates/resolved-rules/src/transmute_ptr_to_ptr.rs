use crate::pointer_site::{Site, call_name};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::transmute_ptr_to_ptr",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub fn lower(node: &SyntaxNode) -> impl Iterator<Item = Site> + '_ {
    let written = ast::CallExpr::cast(node.clone())
        .and_then(|call| call_name(&call))
        .is_some_and(|name| name.text() == "transmute");
    [
        (
            PointerCheck::RawPointerPairTransmute,
            "transmute from a pointer to a pointer",
        ),
        (
            PointerCheck::ReferencePairTransmute,
            "transmute from a reference to a reference",
        ),
    ]
    .into_iter()
    .filter(move |_| written)
    .map(|(check, message)| Site::new(node, node, check, &LINT, message))
}

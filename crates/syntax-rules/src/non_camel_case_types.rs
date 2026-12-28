//! Types, traits, variants and type parameters use upper camel case.
use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxKind, SyntaxNode,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "non_camel_case_types",
    groups: &["nonstandard-style"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    if matches!(
        node.kind(),
        SyntaxKind::STRUCT | SyntaxKind::ENUM | SyntaxKind::UNION
    ) && node.children().filter_map(ast::Attr::cast).any(|attr| {
        attr.as_simple_call().is_some_and(|(name, args)| {
            name == "repr" && crate::attribute_arguments::split(&args).any(|arg| {
                    matches!(arg.as_slice(), [NodeOrToken::Token(token)] if token.text() == "C")
                })
        })
    }) {
        return None;
    }
    let name = if let Some(item) = ast::Struct::cast(node.clone()) {
        item.name()?
    } else if let Some(item) = ast::Enum::cast(node.clone()) {
        item.name()?
    } else if let Some(item) = ast::Union::cast(node.clone()) {
        item.name()?
    } else if let Some(item) = ast::TypeAlias::cast(node.clone()) {
        item.name()?
    } else if let Some(item) = ast::Trait::cast(node.clone()) {
        item.name()?
    } else if let Some(item) = ast::Variant::cast(node.clone()) {
        item.name()?
    } else if let Some(item) = ast::TypeParam::cast(node.clone()) {
        item.name()?
    } else {
        return None;
    };
    let spelling = name.text().trim_start_matches("r#");
    let core = spelling.trim_matches('_');
    let Some(first) = core.chars().next() else {
        return None;
    };
    let bad_underscore = core.chars().zip(core.chars().skip(1)).any(|(left, right)| {
        left == '_' && right.is_alphabetic() || right == '_' && left.is_alphabetic()
    });
    if !bad_underscore && !core.contains("__") && (!first.is_lowercase() || first.is_uppercase()) {
        return None;
    }
    if bad_underscore || core.contains("__") || first.is_lowercase() {
        return Some(Candidate {
            lint: &LINT,
            range: name.syntax().text_range(),
            message: "type, trait, variant or type parameter should have an upper camel case name",
        });
    }
    None
}

#[cfg(test)]
#[path = "tests/non_camel_case_types.rs"]
mod tests;

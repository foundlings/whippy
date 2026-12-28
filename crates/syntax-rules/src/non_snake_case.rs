//! Rust item and binding names conventionally use lowercase snake case.
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "non_snake_case",
    groups: &["nonstandard-style"],
    default: Level::Warn,
};

fn candidate(node: &SyntaxNode) -> Option<Candidate> {
    let (name, sort) = if let Some(item) = ast::Fn::cast(node.clone()) {
        if item.abi().is_some()
            && item
                .attrs()
                .any(|attr| attr.simple_name().as_deref() == Some("no_mangle"))
        {
            return None;
        }
        (item.name()?, "function or method")
    } else if let Some(item) = ast::Module::cast(node.clone()) {
        (item.name()?, "module")
    } else if let Some(item) = ast::RecordField::cast(node.clone()) {
        (item.name()?, "structure field")
    } else if let Some(item) = ast::IdentPat::cast(node.clone()) {
        if item.at_token().is_some() || item.name().is_none() {
            return None;
        }
        (item.name()?, "variable")
    } else {
        return None;
    };
    let spelling = name.text().trim_start_matches("r#");
    let normalized = spelling.trim_matches('_');
    if normalized.contains("__") || normalized.chars().all(|c| c.to_lowercase().eq([c])) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: name.syntax().text_range(),
        message: match sort {
            "function or method" => "function or method should have a snake case name",
            "module" => "module should have a snake case name",
            "structure field" => "structure field should have a snake case name",
            "lifetime" => "lifetime should have a snake case name",
            _ => "variable should have a snake case name",
        },
    })
}

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    candidate(node)
}

#[cfg(test)]
#[path = "tests/non_snake_case.rs"]
mod tests;

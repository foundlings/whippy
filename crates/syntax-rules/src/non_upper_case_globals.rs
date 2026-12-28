//! Constants and statics conventionally use uppercase names.
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "non_upper_case_globals",
    groups: &["nonstandard-style"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let name = if let Some(item) = ast::Static::cast(node.clone()) {
        if node
            .children()
            .filter_map(ast::Attr::cast)
            .any(|attr| attr.simple_name().as_deref() == Some("no_mangle"))
        {
            return None;
        }
        item.name()?
    } else if let Some(item) = ast::Const::cast(node.clone()) {
        item.name()?
    } else if let Some(item) = ast::ConstParam::cast(node.clone()) {
        item.name()?
    } else {
        return None;
    };
    let spelling = name.text().trim_start_matches("r#");
    if spelling.chars().all(|c| c.to_uppercase().eq([c])) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: name.syntax().text_range(),
        message: "constant or static should have an uppercase name",
    })
}

#[cfg(test)]
#[path = "tests/non_upper_case_globals.rs"]
mod tests;

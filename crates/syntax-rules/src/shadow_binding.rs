//! Written local rebinding classification for the Clippy shadow lints.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static SHADOW_SAME: Lint<'static> = Lint {
    name: "clippy::shadow_same",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};
pub static SHADOW_REUSE: Lint<'static> = Lint {
    name: "clippy::shadow_reuse",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};
pub static SHADOW_UNRELATED: Lint<'static> = Lint {
    name: "clippy::shadow_unrelated",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Classification {
    Same,
    Reuse,
    Unrelated,
}

/// Classifies a written let binding against the nearest earlier lexical binding.
pub fn classify(node: &SyntaxNode) -> Option<(Classification, Candidate)> {
    let statement = ast::LetStmt::cast(node.clone())?;
    if statement.syntax().ancestors().any(|ancestor| {
        ast::MacroCall::can_cast(ancestor.kind())
    }) {
        return None;
    }
    let pattern = statement.pat()?;
    let pattern_node = pattern.syntax();
    let name = pattern_node.descendants().find_map(ast::IdentPat::cast)?.name()?.text().to_string();
    let previous = previous_binding(statement.syntax(), &name)?;
    let init = statement.initializer()?.syntax().text().to_string();
    let classification = if direct_self_reference(&init, &name) {
        Classification::Same
    } else if contains_identifier(&init, &name) {
        Classification::Reuse
    } else {
        Classification::Unrelated
    };
    let lint = match classification {
        Classification::Same => &SHADOW_SAME,
        Classification::Reuse => &SHADOW_REUSE,
        Classification::Unrelated => &SHADOW_UNRELATED,
    };
    Some((classification, Candidate {
        lint,
        range: pattern_node.text_range(),
        message: match classification {
            Classification::Same => "binding is shadowed by itself",
            Classification::Reuse => "binding is shadowed after reusing the previous value",
            Classification::Unrelated => "binding shadows a previous unrelated binding",
        },
    }))
}

fn previous_binding(node: &SyntaxNode, name: &str) -> Option<SyntaxNode> {
    let mut current = node.clone();
    while let Some(parent) = current.parent() {
        if ast::StmtList::can_cast(parent.kind()) {
            for sibling in current.siblings(ra_ap_syntax::Direction::Prev).skip(1) {
                if let Some(local) = ast::LetStmt::cast(sibling.clone()) {
                    if local.pat().is_some_and(|pat| contains_identifier(&pat.syntax().text().to_string(), name)) {
                        return Some(sibling);
                    }
                }
            }
            if let Some(function) = parent.ancestors().find_map(ast::Fn::cast) {
                if function.param_list().is_some_and(|params| contains_identifier(&params.syntax().text().to_string(), name)) {
                    return Some(function.syntax().clone());
                }
            }
            return None;
        }
        if ast::BlockExpr::can_cast(parent.kind()) { return None; }
        current = parent;
    }
    None
}

fn direct_self_reference(initializer: &str, name: &str) -> bool {
    let value = initializer.trim().trim_matches('(').trim_matches(')').trim();
    let value = value.strip_prefix('&').or_else(|| value.strip_prefix('*')).unwrap_or(value).trim();
    value == name
}

fn contains_identifier(text: &str, name: &str) -> bool {
    text.split(|character: char| !(character.is_alphanumeric() || character == '_'))
        .any(|part| part == name)
}

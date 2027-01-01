//! Written local rebinding classification for the Clippy shadow lints.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::Lint;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Classification {
    Same,
    Reuse,
    Unrelated,
}

/// Returns a diagnostic for a written let that shadows an earlier binding.
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    classify(node).map(|(_, candidate)| candidate)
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
        Classification::Same => &crate::shadow_same::LINT,
        Classification::Reuse => &crate::shadow_reuse::LINT,
        Classification::Unrelated => &crate::shadow_unrelated::LINT,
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
            if let Some(owner) = parent.ancestors().find(|ancestor| {
                ast::Fn::can_cast(ancestor.kind()) || ast::ClosureExpr::can_cast(ancestor.kind())
            }) {
                let params = ast::Fn::cast(owner.clone()).and_then(|function| function.param_list())
                    .map(|list| list.syntax().clone())
                    .or_else(|| ast::ClosureExpr::cast(owner.clone()).and_then(|closure| closure.param_list()).map(|list| list.syntax().clone()));
                if params.is_some_and(|params| contains_identifier(&params.text().to_string(), name)) {
                    return Some(owner);
                }
            }
            if let Some(arm) = parent.ancestors().find_map(ast::MatchArm::cast)
                && arm.pat().is_some_and(|pattern| contains_identifier(&pattern.syntax().text().to_string(), name)) {
                return Some(arm.syntax().clone());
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

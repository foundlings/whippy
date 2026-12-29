use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::many_single_char_names",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

const LIMIT: usize = 4;

pub struct Finding {
    pub candidate: Candidate,
    pub primary_spans: Vec<TextRange>,
}

pub fn check(function: &ast::Fn, candidates: &mut Vec<Finding>) {
    let Some(body) = crate::function_body(function) else {
        return;
    };
    let mut visible = Vec::new();
    if let Some(parameters) = function.param_list() {
        for pattern in parameters
            .params()
            .filter(|parameter| !crate::conditional(parameter.syntax()))
            .filter_map(|parameter| parameter.pat())
        {
            bind(&pattern, &mut visible);
        }
    }
    for child in body.syntax().children() {
        walk(&child, &mut visible, candidates);
    }
    report(&visible, 0, candidates);
}

fn bind(pattern: &ast::Pat, visible: &mut Vec<(char, TextRange)>) {
    let mut walk = pattern.syntax().preorder();
    while let Some(event) = walk.next() {
        let ra_ap_syntax::WalkEvent::Enter(node) = event else {
            continue;
        };
        if ast::ConstBlockPat::can_cast(node.kind()) {
            walk.skip_subtree();
        } else if let Some(binding) = ast::IdentPat::cast(node) {
            // At-bindings introduce the outer name for this check.
            walk.skip_subtree();
            if let Some(name) = binding.name() {
                let text = name.text();
                let mut chars = text.strip_prefix("r#").unwrap_or(text).chars();
                if let (Some(character), None) = (chars.next(), chars.next())
                    && !visible.iter().any(|(other, _)| *other == character)
                {
                    visible.push((character, name.syntax().text_range()));
                }
            }
        }
    }
}

fn walk(node: &SyntaxNode, visible: &mut Vec<(char, TextRange)>, candidates: &mut Vec<Finding>) {
    let kind = node.kind();
    if ast::Item::can_cast(kind)
        || ast::MatchGuard::can_cast(kind)
        || ast::Pat::can_cast(kind)
        || ast::Type::can_cast(kind)
        || ast::Attr::can_cast(kind)
        || ast::ParamList::can_cast(kind)
        || crate::conditional(node)
    {
        return;
    }
    if let Some(local) = ast::LetStmt::cast(node.clone()) {
        if let Some(initializer) = local.initializer() {
            walk(initializer.syntax(), visible, candidates);
        }
        if let Some(pattern) = local.pat() {
            bind(&pattern, visible);
        }
        if let Some(branch) = local.let_else().and_then(|branch| branch.block_expr()) {
            walk(branch.syntax(), visible, candidates);
        }
        return;
    }
    let inherited = visible.len();
    let fresh_scope = ast::BlockExpr::can_cast(kind) || ast::MatchArm::can_cast(kind);
    if let Some(arm) = ast::MatchArm::cast(node.clone())
        && let Some(pattern) = arm.pat()
    {
        bind(&pattern, visible);
    }
    for child in node.children() {
        walk(&child, visible, candidates);
    }
    if fresh_scope {
        report(visible, inherited, candidates);
        visible.truncate(inherited);
    }
}

fn report(visible: &[(char, TextRange)], inherited: usize, candidates: &mut Vec<Finding>) {
    if visible.len() > LIMIT.max(inherited)
        && let Some((_, first)) = visible.first()
    {
        candidates.push(Finding {
            candidate: Candidate {
                lint: &LINT,
                range: *first,
                message: "too many bindings with single-character names in scope",
            },
            primary_spans: visible.iter().map(|(_, range)| *range).collect(),
        });
    }
}

#[cfg(test)]
#[path = "tests/many_single_char_names.rs"]
mod tests;

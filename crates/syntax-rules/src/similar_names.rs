use ra_ap_syntax::{
    AstNode, SyntaxNode, WalkEvent,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::similar_names",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub fn check(function: &ast::Fn, candidates: &mut Vec<Candidate>) {
    if function
        .attrs()
        .any(|attr| attr.simple_name().is_some_and(|name| name == "test"))
    {
        return;
    }
    let Some(body) = crate::function_body(function) else {
        return;
    };
    let mut names = Vec::new();
    if let Some(params) = function.param_list() {
        for param in params
            .params()
            .filter(|param| !crate::conditional(param.syntax()))
        {
            if let Some(pattern) = param.pat() {
                bind(&pattern, &mut names, candidates);
            }
        }
    }
    walk(body.syntax(), &mut names, candidates);
}

fn walk(node: &SyntaxNode, names: &mut Vec<String>, candidates: &mut Vec<Candidate>) {
    let kind = node.kind();
    if ast::Item::can_cast(kind)
        || ast::Pat::can_cast(kind)
        || ast::Type::can_cast(kind)
        || ast::Attr::can_cast(kind)
        || crate::conditional(node)
    {
        return;
    }
    if let Some(local) = ast::LetStmt::cast(node.clone()) {
        if let Some(initializer) = local.initializer() {
            let inherited = names.len();
            walk(initializer.syntax(), names, candidates);
            names.truncate(inherited);
        }
        if let Some(branch) = local.let_else().as_ref().and_then(ast::LetElse::block_expr) {
            walk(branch.syntax(), names, candidates);
        }
        if let Some(pattern) = local.pat() {
            bind(&pattern, names, candidates);
        }
        return;
    }
    let inherited = names.len();
    if let Some(arm) = ast::MatchArm::cast(node.clone())
        && let Some(pattern) = arm.pat()
    {
        bind(&pattern, names, candidates);
    }
    for child in node.children() {
        walk(&child, names, candidates);
    }
    if ast::BlockExpr::can_cast(kind) || ast::MatchArm::can_cast(kind) {
        names.truncate(inherited);
    }
}

fn bind(pattern: &ast::Pat, names: &mut Vec<String>, candidates: &mut Vec<Candidate>) {
    let mut walk = pattern.syntax().preorder();
    while let Some(event) = walk.next() {
        let WalkEvent::Enter(node) = event else {
            continue;
        };
        if let Some(alternative) = ast::OrPat::cast(node.clone()) {
            walk.skip_subtree();
            if let Some(first) = alternative.pats().next() {
                bind(&first, names, candidates);
            }
        } else if ast::ConstBlockPat::can_cast(node.kind()) {
            walk.skip_subtree();
        } else if let Some(binding) = ast::IdentPat::cast(node) {
            walk.skip_subtree();
            if binding
                .syntax()
                .parent()
                .and_then(ast::RecordPatField::cast)
                .is_some_and(|field| field.colon_token().is_none())
            {
                continue;
            }
            let Some(name) = binding.name() else { continue };
            let text = name.text();
            let text = text.strip_prefix("r#").unwrap_or(text);
            if text.starts_with('_')
                || text.chars().any(char::is_uppercase)
                || text.chars().count() < 3
            {
                continue;
            }
            if names.iter().any(|previous| similar(previous, text)) {
                candidates.push(Candidate {
                    lint: &LINT,
                    range: name.syntax().text_range(),
                    message: "binding's name is too similar to existing binding",
                });
            } else if !names.iter().any(|previous| previous == text) {
                names.push(text.to_owned());
            }
        }
    }
}

const EXEMPTIONS: &[&[&str]] = &[
    &["parsed", "parser"],
    &["lhs", "rhs"],
    &["tx", "rx"],
    &["set", "get"],
    &["args", "arms"],
    &["qpath", "path"],
    &["lit", "lint"],
    &["wparam", "lparam"],
    &["iter", "item"],
];

fn similar(left: &str, right: &str) -> bool {
    if EXEMPTIONS.iter().any(|group| {
        [left, right].iter().all(|name| {
            group
                .iter()
                .any(|word| name.starts_with(word) || name.ends_with(word))
        })
    }) {
        return false;
    }
    let (Some(first), Some(second)) = (left.chars().next(), right.chars().next()) else {
        return false;
    };
    if first != second
        && !matches!(
            (first, second),
            ('l' | 'i' | '1', 'l' | 'i' | '1') | ('u', 'v') | ('v', 'u')
        )
    {
        return false;
    }
    let left_len = left.chars().count();
    let right_len = right.chars().count();
    if left_len == right_len {
        if left_len == 3 {
            return false;
        }
        let mut differences = left
            .chars()
            .zip(right.chars())
            .enumerate()
            .filter(|(_, (a, b))| a != b && !(a.is_numeric() && b.is_numeric()));
        let (Some((index, _)), None) = (differences.next(), differences.next()) else {
            return false;
        };
        return (index != 0 || left.chars().nth(1) != Some('_'))
            && (index.saturating_add(1) != left_len
                || left.chars().nth(index.saturating_sub(1)) != Some('_'));
    }
    if left_len.abs_diff(right_len) != 1 {
        return false;
    }
    let (shorter, longer) = if left_len < right_len {
        (left, right)
    } else {
        (right, left)
    };
    let mut longer = longer.chars();
    let mut shorter = shorter.chars();
    while let (Some(a), Some(b)) = (shorter.next(), longer.next()) {
        if a != b {
            return longer.next() == Some(a) && shorter.eq(longer);
        }
    }
    false
}

#[cfg(test)]
#[path = "tests/similar_names.rs"]
mod tests;

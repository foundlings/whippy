//! Find alternatives whose shared constructor can surround an inner or-pattern.
use crate::{msrv, pattern_sites::unparenthesized};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnested_or_patterns",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let parent = node.parent()?;
    if !matches!(
        parent.kind(),
        ra_ap_syntax::SyntaxKind::MATCH_ARM
            | ra_ap_syntax::SyntaxKind::LET_EXPR
            | ra_ap_syntax::SyntaxKind::LET_STMT
            | ra_ap_syntax::SyntaxKind::PARAM
    ) {
        return None;
    }
    let pattern = ast::Pat::cast(node.clone())?;
    if !node
        .descendants()
        .filter_map(ast::OrPat::cast)
        .any(|or| can_nest(&or))
        || !msrv::supports_at(node, (1, 53))
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: pattern.syntax().text_range(),
        message: "unnested or-patterns",
    })
}

fn can_nest(or: &ast::OrPat) -> bool {
    let mut alternatives = Vec::new();
    for pattern in or.pats().filter_map(unparenthesized) {
        if matches!(pattern, ast::Pat::OrPat(_)) {
            return true;
        }
        if matches!(
            &pattern,
            ast::Pat::TuplePat(_)
                | ast::Pat::TupleStructPat(_)
                | ast::Pat::SlicePat(_)
                | ast::Pat::DerefPat(_)
                | ast::Pat::RefPat(_)
                | ast::Pat::RecordPat(_)
        ) || matches!(&pattern, ast::Pat::IdentPat(binding) if binding.pat().is_some())
        {
            alternatives.push(pattern);
        }
    }
    for (index, left) in alternatives.iter().enumerate() {
        if alternatives
            .iter()
            .skip(index.saturating_add(1))
            .any(|right| share_constructor(left, right))
        {
            return true;
        }
    }
    false
}

fn same_tokens(left: &SyntaxNode, right: &SyntaxNode) -> bool {
    fn tokens(node: &SyntaxNode) -> impl Iterator<Item = ra_ap_syntax::SyntaxToken> {
        node.descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .filter(|token| !token.kind().is_trivia())
    }
    let mut left = tokens(left);
    let mut right = tokens(right);
    loop {
        match (left.next(), right.next()) {
            (Some(left), Some(right)) if left.text() == right.text() => {},
            (None, None) => return true,
            _ => return false,
        }
    }
}

fn compatible_fields(
    left: impl Iterator<Item = ast::Pat>,
    right: impl Iterator<Item = ast::Pat>,
) -> bool {
    let mut left = left.filter_map(unparenthesized);
    let mut right = right.filter_map(unparenthesized);
    let mut has_field = false;
    let mut differs = false;
    loop {
        match (left.next(), right.next()) {
            (Some(left), Some(right)) => {
                let rest = matches!(left, ast::Pat::RestPat(_));
                if rest != matches!(right, ast::Pat::RestPat(_)) {
                    return false;
                }
                has_field |= !rest;
                if !same_tokens(left.syntax(), right.syntax()) {
                    if differs {
                        return false;
                    }
                    differs = true;
                }
            },
            (None, None) => return has_field,
            _ => return false,
        }
    }
}

fn share_constructor(left: &ast::Pat, right: &ast::Pat) -> bool {
    use ast::Pat;
    match (left, right) {
        (Pat::TupleStructPat(left), Pat::TupleStructPat(right)) => {
            left.path()
                .zip(right.path())
                .is_some_and(|(left, right)| same_tokens(left.syntax(), right.syntax()))
                && compatible_fields(left.fields(), right.fields())
        },
        (Pat::TuplePat(left), Pat::TuplePat(right)) => {
            compatible_fields(left.fields(), right.fields())
        },
        (Pat::SlicePat(left), Pat::SlicePat(right)) => compatible_fields(left.pats(), right.pats()),
        (Pat::DerefPat(_), Pat::DerefPat(_)) => true,
        (Pat::RefPat(left), Pat::RefPat(right)) => {
            left.mut_token().is_some() && right.mut_token().is_some()
        },
        (Pat::IdentPat(left), Pat::IdentPat(right)) => {
            left.pat().is_some()
                && right.pat().is_some()
                && left.ref_token().is_some() == right.ref_token().is_some()
                && left.mut_token().is_some() == right.mut_token().is_some()
                && binding_name(left) == binding_name(right)
        },
        (Pat::RecordPat(left), Pat::RecordPat(right)) => records_share_constructor(left, right),
        _ => false,
    }
}

fn binding_name(binding: &ast::IdentPat) -> Option<String> {
    use ast::HasName;
    Some(binding.name()?.text().to_string())
}

fn records_share_constructor(left: &ast::RecordPat, right: &ast::RecordPat) -> bool {
    let Some((left_path, right_path)) = left.path().zip(right.path()) else {
        return false;
    };
    let Some((left, right)) = left
        .record_pat_field_list()
        .zip(right.record_pat_field_list())
    else {
        return false;
    };
    if !same_tokens(left_path.syntax(), right_path.syntax())
        || left.rest_pat().is_some() != right.rest_pat().is_some()
        || left.fields().count() != right.fields().count()
    {
        return false;
    }

    let mut changed = false;
    let mut explicit = false;
    for field in left.fields() {
        let Some(name) = field
            .name_ref()
            .map(|name| name.text().to_string())
            .or_else(|| {
                let ast::Pat::IdentPat(binding) = field.pat()? else {
                    return None;
                };
                binding_name(&binding)
            })
        else {
            return false;
        };
        let Some(other) = right.fields().find(|other| {
            if let Some(other) = other.name_ref() {
                other.text() == name
            } else if let Some(ast::Pat::IdentPat(binding)) = other.pat() {
                binding_name(&binding).as_deref() == Some(name.as_str())
            } else {
                false
            }
        }) else {
            return false;
        };
        let may_vary = field.colon_token().is_some() || other.colon_token().is_some();
        explicit |= may_vary;
        if !same_tokens(field.syntax(), other.syntax()) {
            if !may_vary || changed {
                return false;
            }
            changed = true;
        }
    }
    explicit
}

#[cfg(test)]
#[path = "tests/unnested_or_patterns.rs"]
mod tests;

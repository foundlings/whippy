//! A rest pattern also matches the contiguous wildcards beside it.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unneeded_wildcard_pattern",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub static REST_PATTERN_ACCESSIBLE_FIELD: Lint<'static> = Lint {
    name: "clippy::rest_pattern_accessible_field",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

fn candidate(range: TextRange, only_one: bool) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: if only_one {
            "this pattern is unneeded as the `..` pattern can match that element"
        } else {
            "these patterns are unneeded as the `..` pattern can match those elements"
        },
    }
}

fn tuple(fields: impl Iterator<Item = ast::Pat>) -> [Option<Candidate>; 2] {
    let fields: Vec<_> = fields.collect();
    let Some((index, rest)) = fields
        .iter()
        .enumerate()
        .find(|(_, pat)| matches!(pat, ast::Pat::RestPat(_)))
    else {
        return [None, None];
    };
    let range = rest.syntax().text_range();
    let wildcard = |pat: &&ast::Pat| matches!(pat, ast::Pat::WildcardPat(_));
    let left = fields
        .iter()
        .take(index)
        .rev()
        .take_while(wildcard)
        .enumerate()
        .last();
    let right = fields
        .iter()
        .skip(index.saturating_add(1))
        .take_while(wildcard)
        .enumerate()
        .last();
    [
        left.map(|(count, field)| {
            candidate(
                TextRange::new(field.syntax().text_range().start(), range.start()),
                count == 0,
            )
        }),
        right.map(|(count, field)| {
            candidate(
                TextRange::new(range.end(), field.syntax().text_range().end()),
                count == 0,
            )
        }),
    ]
}

#[must_use]
pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) -> Option<Candidate> {
    let Some(pattern) = ast::Pat::cast(node.clone()) else {
        return None;
    };
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only tuple and record pattern rest syntax is covered"
    )]
    match pattern {
        ast::Pat::TuplePat(pattern) => {
            candidates.extend(tuple(pattern.fields()).into_iter().flatten())
        },
        ast::Pat::TupleStructPat(pattern) => {
            candidates.extend(tuple(pattern.fields()).into_iter().flatten())
        },
        ast::Pat::RecordPat(pattern) => {
            let fields = pattern.record_pat_field_list()?;
            let rest = fields.rest_pat()?.syntax().text_range();
            let fields: Vec<_> = fields.fields().collect();
            let (count, field) = fields
                .iter()
                .rev()
                .take_while(|field| matches!(field.pat(), Some(ast::Pat::WildcardPat(_))))
                .enumerate()
                .last()?;
            return Some(candidate(
                TextRange::new(field.syntax().text_range().start(), rest.start()),
                count == 0,
            ));
        },
        _ => {},
    }
    None
}

#[cfg(test)]
#[path = "tests/unneeded_wildcard_pattern.rs"]
mod tests;

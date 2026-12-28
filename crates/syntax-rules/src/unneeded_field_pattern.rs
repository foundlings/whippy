//! Explicit wildcard fields can be omitted from a record pattern.
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unneeded_field_pattern",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    if !ast::RecordPatFieldList::can_cast(node.kind()) {
        return;
    }
    let Some(fields) = ast::RecordPatFieldList::cast(node.clone()) else {
        return;
    };
    let wildcard =
        |field: &ast::RecordPatField| matches!(field.pat(), Some(ast::Pat::WildcardPat(_)));
    if fields.r_curly_token().is_none()
        || fields.fields().any(|field| field.attrs().next().is_some())
    {
        return;
    }
    let mut wildcards = fields.fields().filter(wildcard);
    let Some(first) = wildcards.next() else {
        return;
    };
    if fields.fields().all(|field| wildcard(&field)) {
        let Some(pattern) = node.parent() else {
            return;
        };
        candidates.push(Candidate {
            lint: &LINT,
            range: pattern.text_range(),
            message: "all the struct fields are matched to a wildcard pattern, consider using `..`",
        });
    } else {
        candidates.extend(std::iter::once(first).chain(wildcards).map(|field| Candidate {
            lint: &LINT,
            range: field.syntax().text_range(),
            message: "you matched a field with a wildcard pattern, consider using `..` instead",
        }));
    }
}

#[cfg(test)]
#[path = "tests/unneeded_field_pattern.rs"]
mod tests;

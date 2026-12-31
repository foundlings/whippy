//! A leading where clause on a written associated type definition is deprecated.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "deprecated_where_clause_location",
    groups: &[],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let item = ast::TypeAlias::cast(node.clone())?;
    let list = item.syntax().parent()?;
    if !ast::AssocItemList::can_cast(list.kind()) {
        return None;
    }
    let implementation = list.parent().and_then(ast::Impl::cast)?;
    if implementation.trait_().is_none() {
        return None;
    }
    let equals = item.eq_token()?;
    let clause = item
        .syntax()
        .children()
        .filter_map(ast::WhereClause::cast)
        .find(|clause| clause.syntax().text_range().start() < equals.text_range().start())?;
    let keyword = clause.syntax().first_token()?;
    if keyword.kind() != SyntaxKind::WHERE_KW {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: keyword.text_range(),
        message: "where clause precedes the associated type value",
    })
}

#[cfg(test)]
#[path = "tests/deprecated_where_clause_location.rs"]
mod tests;

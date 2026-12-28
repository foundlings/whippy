use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::empty_enum_variants_with_brackets",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode, bare_constructor: impl FnOnce(&str) -> bool) -> Option<Candidate> {
    let variant = ast::Variant::cast(node.clone())?;
    let name = variant.name()?;
    let list = variant.field_list()?;
    match &list {
        ast::FieldList::RecordFieldList(list) if list.fields().next().is_none() => {},
        ast::FieldList::TupleFieldList(list) if list.fields().next().is_none() => {
            let item = ast::Enum::cast(node.parent()?.parent()?)?;
            if item
                .visibility()
                .is_some_and(|vis| vis.visibility_inner().is_none())
                || bare_constructor(name.text().strip_prefix("r#").unwrap_or(name.text()))
            {
                return None;
            }
        },
        ast::FieldList::RecordFieldList(_) | ast::FieldList::TupleFieldList(_) => return None,
    }
    let fields = list.syntax();
    if fields.children_with_tokens().any(|part| {
        part.kind() != ra_ap_syntax::SyntaxKind::WHITESPACE
            && part
                .as_token()
                .is_some_and(|token| !matches!(token.text(), "{" | "}" | "(" | ")"))
    }) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(name.syntax().text_range().end(), fields.text_range().end()),
        message: "enum variant has empty brackets",
    })
}

#[cfg(test)]
#[path = "tests/empty_enum_variants_with_brackets.rs"]
mod tests;

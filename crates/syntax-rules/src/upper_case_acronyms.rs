use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::upper_case_acronyms",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    if node
        .parent()
        .is_some_and(|parent| ast::AssocItemList::can_cast(parent.kind()))
    {
        return;
    }

    fn private_name(item: &(impl HasName + HasVisibility)) -> Option<ast::Name> {
        item.visibility()
            .is_none_or(|vis| vis.visibility_inner().is_some())
            .then(|| item.name())
            .flatten()
    }

    let name = match ast::Item::cast(node.clone()) {
        Some(ast::Item::Struct(item)) => private_name(&item),
        Some(ast::Item::Trait(item)) => private_name(&item),
        Some(ast::Item::TypeAlias(item)) => private_name(&item),
        Some(ast::Item::Enum(item)) => {
            let Some(name) = private_name(&item) else {
                return;
            };
            if let Some(list) = item.variant_list() {
                candidates.extend(
                    list.variants()
                        .filter_map(|variant| acronym(&variant.name()?)),
                );
            }
            Some(name)
        },
        _ => None,
    };
    candidates.extend(name.as_ref().and_then(acronym));
}

fn acronym(name: &ast::Name) -> Option<Candidate> {
    let raw = name.text();
    let text = raw.strip_prefix("r#").unwrap_or(raw);
    (text.len() >= 3 && text.bytes().all(|byte| byte.is_ascii_uppercase())).then(|| Candidate {
        lint: &LINT,
        range: name.syntax().text_range(),
        message: "name contains a capitalized acronym",
    })
}

#[cfg(test)]
#[path = "tests/upper_case_acronyms.rs"]
mod tests;

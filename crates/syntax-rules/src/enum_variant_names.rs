use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::enum_variant_names",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    let Some(item) = ast::Enum::cast(node.clone()) else {
        return;
    };
    if item
        .visibility()
        .is_some_and(|vis| vis.visibility_inner().is_none())
    {
        return;
    }
    let (Some(name), Some(list)) = (item.name(), item.variant_list()) else {
        return;
    };
    let variants: Vec<_> = list.variants().collect();
    if variants.len() < 3
        || variants
            .iter()
            .any(|variant| crate::conditional(variant.syntax()))
    {
        return;
    }
    let name = name.text();
    let name = name.strip_prefix("r#").unwrap_or(name);
    let mut words = Vec::new();
    for variant in variants {
        let Some(ident) = variant.name() else { return };
        let text = ident.text();
        let text = text.strip_prefix("r#").unwrap_or(text);
        let Some(range) = crate::item_span(variant.syntax()) else {
            return;
        };
        if !mirrors_type(&variant, text) {
            if text.strip_prefix(name).is_some_and(|rest| {
                let mut characters = rest.chars();
                matches!((characters.next(), characters.next()),
                    (Some(first), Some(second)) if !first.is_lowercase() && !second.is_numeric())
            }) {
                candidates.push(Candidate {
                    lint: &LINT,
                    range,
                    message: "variant name starts with the enum's name",
                });
            }
            if text.ends_with(name) {
                candidates.push(Candidate {
                    lint: &LINT,
                    range,
                    message: "variant name ends with the enum's name",
                });
            }
        }
        words.push(
            split(text)
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        );
    }
    if let Some(message) = common_affix(&words)
        && let Some(range) = crate::item_span(node)
    {
        candidates.push(Candidate {
            lint: &LINT,
            range,
            message,
        });
    }
}

fn mirrors_type(variant: &ast::Variant, name: &str) -> bool {
    let Some(ast::FieldList::TupleFieldList(list)) = variant.field_list() else {
        return false;
    };
    let mut fields = list.fields();
    let (Some(field), None) = (fields.next(), fields.next()) else {
        return false;
    };
    let Some(ast::Type::PathType(ty)) = field.ty() else {
        return false;
    };
    let mut path = ty.path();
    while let Some(segment) = path {
        if segment
            .segment()
            .as_ref()
            .and_then(ast::PathSegment::name_ref)
            .is_some_and(|part| part.text() == name)
        {
            return true;
        }
        path = segment.qualifier();
    }
    false
}

// Only the trailing cased sequence contributes CamelCase boundaries.
fn split(name: &str) -> Vec<&str> {
    if !name.ends_with(char::is_lowercase) {
        return vec![name];
    }
    let mut words = Vec::new();
    let mut end = name.len();
    for (index, character) in name.char_indices().rev() {
        if character.is_uppercase() {
            words.extend(name.get(index..end));
            end = index;
        } else if !character.is_lowercase() {
            break;
        }
    }
    if end != 0 {
        words.extend(name.get(..end));
    }
    words.reverse();
    words
}

fn common_affix(words: &[Vec<String>]) -> Option<&'static str> {
    let first = words.first()?;
    if words.iter().any(|parts| parts.len() < 2) {
        return None;
    }
    let shared_prefix = words.iter().skip(1).fold(first.len(), |shared, parts| {
        shared.min(
            first
                .iter()
                .zip(parts)
                .take_while(|(left, right)| left == right)
                .count(),
        )
    });
    if first
        .iter()
        .take(shared_prefix)
        .any(|word| word != "_" && !word.is_empty())
    {
        return Some("all variants have the same prefix");
    }
    let suffix = first.last()?;
    words
        .iter()
        .all(|parts| parts.last() == Some(suffix))
        .then_some("all variants have the same postfix")
}

#[cfg(test)]
#[path = "tests/enum_variant_names.rs"]
mod tests;

//! Which unchanged enums can have grown because a type they hold changed.
//! Types are joined by name alone, so a namesake only costs a question more.

use std::collections::{BTreeSet, HashMap};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};

/// A type declaration and the type names written inside it.
pub struct Declaration {
    name: String,
    holds: Vec<String>,
    fields: Vec<String>,
    /// The whole node, for an enum.
    enumeration: Option<TextRange>,
}

impl Declaration {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let kind = node.kind();
        let type_declaration = ast::Enum::can_cast(kind)
            || ast::Struct::can_cast(kind)
            || ast::Union::can_cast(kind)
            || ast::TypeAlias::can_cast(kind);
        if !type_declaration {
            return None;
        }
        let name = node.children().find_map(ast::Name::cast)?;
        let enumeration = ast::Enum::can_cast(kind).then(|| node.text_range());
        let holds = node
            .descendants()
            .filter_map(ast::PathType::cast)
            .filter_map(|written| written.path()?.segment()?.name_ref())
            .map(|name| name.text().to_string())
            .collect();
        Some(Self {
            name: name.text().to_string(),
            fields: node
                .children()
                .filter_map(ast::RecordFieldList::cast)
                .flat_map(|fields| fields.fields())
                .filter_map(|field| field.syntax().children().find_map(ast::Name::cast))
                .map(|name| name.text().to_string())
                .collect(),
            holds,
            enumeration,
        })
    }

    /// Whether a held name, or what the file renamed to it, is in `names`.
    fn holds_any(&self, renames: &[(String, String)], names: &BTreeSet<&str>) -> bool {
        self.holds.iter().any(|held| {
            names.contains(held.as_str())
                || renames
                    .iter()
                    .any(|(from, to)| to == held && names.contains(from.as_str()))
        })
    }
}

/// The declarations of one walked file and its `use a as b` pairs.
#[derive(Clone, Copy)]
pub struct Declared<'a> {
    pub declarations: &'a [Declaration],
    pub renames: &'a [(String, String)],
}

/// The names declared in changed files and every type that holds one of them.
#[must_use]
pub fn grown<'a>(changed: &[Declared<'a>], all: &[Declared<'a>]) -> BTreeSet<&'a str> {
    grown_with_work(changed, all, || {}, |_| {})
}

fn grown_with_work<'a>(
    changed: &[Declared<'a>],
    all: &[Declared<'a>],
    mut visit_declaration: impl FnMut(),
    mut expand: impl FnMut(&'a str),
) -> BTreeSet<&'a str> {
    let mut names = changed
        .iter()
        .flat_map(|file| file.declarations)
        .map(|declaration| declaration.name.as_str())
        .collect::<BTreeSet<_>>();
    if names.is_empty() {
        return names;
    }

    let mut holders = HashMap::<&str, Vec<&str>>::new();
    for file in all {
        let mut originals = HashMap::<&str, Vec<&str>>::new();
        for (original, renamed) in file.renames {
            originals.entry(renamed).or_default().push(original);
        }
        for declaration in file.declarations {
            visit_declaration();
            let holder = declaration.name.as_str();
            for held in &declaration.holds {
                // Written names and their file-local originals each reach this holder.
                holders.entry(held).or_default().push(holder);
                if let Some(sources) = originals.get(held.as_str()) {
                    for &original in sources {
                        holders.entry(original).or_default().push(holder);
                    }
                }
            }
        }
    }

    let mut pending = names.iter().copied().collect::<Vec<_>>();
    while let Some(name) = pending.pop() {
        expand(name);
        if let Some(reached) = holders.get(name) {
            for &holder in reached {
                if names.insert(holder) {
                    pending.push(holder);
                }
            }
        }
    }
    names
}

/// The enums of one file that hold a grown type.
#[must_use]
pub fn enumerations(file: Declared<'_>, grown: &BTreeSet<&str>) -> Vec<TextRange> {
    file.declarations
        .iter()
        .filter(|declaration| declaration.holds_any(file.renames, grown))
        .filter_map(|declaration| declaration.enumeration)
        .collect()
}

#[cfg(test)]
#[path = "tests/held_types.rs"]
mod tests;

/// A change to a field's type can alter layout but cannot add a field to its holder.
#[derive(Default)]
pub struct Changes<'a> {
    pub layouts: BTreeSet<&'a str>,
    pub fields: std::collections::BTreeMap<&'a str, BTreeSet<&'a str>>,
}

impl<'a> Changes<'a> {
    pub fn between(changed: &[Declared<'a>], all: &[Declared<'a>]) -> Self {
        let mut result = Self {
            layouts: grown(changed, all),
            ..Self::default()
        };
        for item in changed.iter().flat_map(|file| file.declarations) {
            if !item.fields.is_empty() {
                result
                    .fields
                    .entry(&item.name)
                    .or_default()
                    .extend(item.fields.iter().map(String::as_str));
            }
        }
        result
    }
}

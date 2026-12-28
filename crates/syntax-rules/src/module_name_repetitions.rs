use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::module_name_repetitions",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let item = ast::Item::cast(node.clone())?;
    let list = ast::ItemList::cast(node.parent()?)?;
    let module = ast::Module::cast(list.syntax().parent()?)?;
    if !is_public(&module) {
        return None;
    }
    let module = module.name()?;
    let container = camel(module.text());
    let (name, range) = match item {
        ast::Item::Const(item) => public_name(&item)?,
        ast::Item::Enum(item) => public_name(&item)?,
        ast::Item::Fn(item) => public_name(&item)?,
        ast::Item::Module(item) => public_name(&item)?,
        ast::Item::Static(item) => public_name(&item)?,
        ast::Item::Struct(item) => public_name(&item)?,
        ast::Item::Trait(item) => public_name(&item)?,
        ast::Item::TypeAlias(item) => public_name(&item)?,
        ast::Item::Union(item) => public_name(&item)?,
        ast::Item::Use(item) if is_public(&item) => {
            let tree = item.use_tree()?;
            if tree.star_token().is_some() || tree.use_tree_list().is_some() {
                return None;
            }
            if let Some(rename) = tree.rename() {
                let name = rename.name()?;
                (camel(name.text()), name.syntax().text_range())
            } else {
                let name = tree.path()?.segment()?.name_ref()?;
                (camel(name.text()), name.syntax().text_range())
            }
        },
        ast::Item::AsmExpr(_)
        | ast::Item::ExternBlock(_)
        | ast::Item::ExternCrate(_)
        | ast::Item::Impl(_)
        | ast::Item::MacroCall(_)
        | ast::Item::MacroDef(_)
        | ast::Item::MacroRules(_)
        | ast::Item::Use(_) => return None,
    };
    if name == container || container.is_empty() {
        return None;
    }
    let message = if name
        .strip_prefix(&container)
        .and_then(|tail| tail.chars().next())
        .is_some_and(|character| {
            character == '_' || character.is_uppercase() || character.is_numeric()
        }) {
        "item name starts with its containing module's name"
    } else if name.strip_suffix(&container).is_some_and(|head| {
        !head.is_empty() && !matches!(head, "To" | "As" | "Into" | "From" | "TryInto" | "TryFrom")
    }) {
        "item name ends with its containing module's name"
    } else {
        return None;
    };
    Some(Candidate {
        lint: &LINT,
        range,
        message,
    })
}

fn is_public(item: &impl HasVisibility) -> bool {
    item.visibility()
        .is_some_and(|vis| vis.visibility_inner().is_none())
}

fn public_name(item: &(impl HasName + HasVisibility)) -> Option<(String, TextRange)> {
    if !is_public(item) {
        return None;
    }
    let name = item.name()?;
    Some((camel(name.text()), name.syntax().text_range()))
}

fn camel(text: &str) -> String {
    let text = text.strip_prefix("r#").unwrap_or(text);
    if text.chars().any(char::is_uppercase) {
        return text.to_owned();
    }
    text.split('_')
        .filter(|word| !word.is_empty())
        .flat_map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .into_iter()
                .flat_map(char::to_uppercase)
                .chain(chars)
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/module_name_repetitions.rs"]
mod tests;

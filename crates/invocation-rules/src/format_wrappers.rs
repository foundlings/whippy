use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs, HasName},
};
use std::{cell::OnceCell, collections::HashMap};

/// A file-local index built on the first nonstandard macro invocation.
#[derive(Default)]
pub struct FormatWrappers(OnceCell<HashMap<String, bool>>);

impl FormatWrappers {
    pub(crate) fn contains(&self, call: &ast::MacroCall, name: &str) -> bool {
        let definitions = self.0.get_or_init(|| collect(call.syntax()));
        definitions.get(name) == Some(&true) && !definitions.contains_key("println")
    }
}

fn collect(node: &SyntaxNode) -> HashMap<String, bool> {
    let mut definitions = HashMap::new();
    let Some(root) = node.ancestors().last() else {
        return definitions;
    };
    for definition in root.descendants().filter_map(ast::MacroRules::cast) {
        let Some(name) = definition.name() else {
            continue;
        };
        definitions
            .entry(name.text().to_owned())
            .and_modify(|unique| *unique = false)
            .or_insert_with(|| marked(&definition));
    }
    definitions
}

fn tokens(node: &SyntaxNode) -> String {
    node.descendants_with_tokens()
        .filter_map(|part| part.into_token())
        .filter(|token| !token.kind().is_trivia())
        .map(|token| token.text().to_owned())
        .collect()
}

fn marked(definition: &ast::MacroRules) -> bool {
    if !definition
        .attrs()
        .any(|attr| tokens(attr.syntax()) == "#[clippy::format_args]")
    {
        return false;
    }
    let Some(tree) = definition.token_tree() else {
        return false;
    };
    let text = tokens(tree.syntax());
    let Some(pattern) = text.strip_prefix("{($") else {
        return false;
    };
    let Some((flag, rest)) = pattern.split_once(":expr,$($") else {
        return false;
    };
    let Some((args, expansion)) = rest.split_once(":tt)*)=>{{if$") else {
        return false;
    };
    if ![flag, args]
        .into_iter()
        .all(|name| !name.is_empty() && name.chars().all(|c| c == '_' || c.is_alphanumeric()))
    {
        return false;
    }
    let Some(output) = expansion
        .strip_prefix(flag)
        .and_then(|rest| rest.strip_prefix("{println!($($"))
        .and_then(|rest| rest.strip_prefix(args))
    else {
        return false;
    };
    matches!(output, ")*)}}};}" | ")*)}}}}" | ")*);}}};}" | ")*);}}}}")
}

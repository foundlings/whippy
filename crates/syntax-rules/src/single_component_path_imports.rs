use std::collections::{BTreeMap, BTreeSet};

use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, TextSize,
    ast::{self, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::single_component_path_imports",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Scope {
    Root,
    InlineModule(TextSize),
}

struct Import {
    scope: Scope,
    name: String,
    range: TextRange,
}

#[derive(Default)]
pub struct Imports {
    bare: Vec<Import>,
    qualified: BTreeMap<Scope, BTreeSet<String>>,
    macros: BTreeMap<Scope, BTreeSet<String>>,
}

impl Imports {
    pub fn observe(&mut self, node: &SyntaxNode) {
        if ast::Use::can_cast(node.kind()) {
            if let Some(import) = ast::Use::cast(node.clone()) {
                self.observe_import(&import);
            }
        } else if ast::MacroRules::can_cast(node.kind())
            && let Some(scope) = direct_scope(node)
            && let Some(name) =
                ast::MacroRules::cast(node.clone()).and_then(|definition| definition.name())
        {
            record(&mut self.macros, scope, identifier(name.text()));
        } else if ast::Path::can_cast(node.kind())
            && let Some(path) = ast::Path::cast(node.clone())
            && let Some(prefix) = path.qualifier()
            && unqualified(&prefix).is_some_and(|name| name.text() == "self")
            && let Some(reference) = self_reference(&path)
            && let Some(name) = path.segment().and_then(|segment| segment.name_ref())
        {
            let name = identifier(name.text());
            match reference {
                SelfReference::ModuleImport(scope) => record(&mut self.qualified, scope, name),
                SelfReference::OtherSyntax => {
                    // Clippy keeps root imports used through self-qualified
                    // expressions and types in inline modules as well.
                    record(&mut self.qualified, Scope::Root, name);
                    for module in node.ancestors().filter_map(ast::Module::cast) {
                        record(&mut self.qualified, module_scope(&module), name);
                    }
                },
            }
        }
    }

    fn observe_import(&mut self, import: &ast::Use) {
        let Some(tree) = import.use_tree() else {
            return;
        };
        if import
            .visibility()
            .is_some_and(|visibility| visibility.visibility_inner().is_none())
        {
            return;
        }
        let Some(scope) = direct_scope(import.syntax()) else {
            return;
        };
        // A macro re-export depends on definitions already in scope at this item.
        let macros = self.macros.get(&scope);
        let redundant = |tree: &ast::UseTree, range| {
            bare(tree, scope, range)
                .filter(|import| !macros.is_some_and(|names| names.contains(&import.name)))
        };
        if let Some(group) = tree.use_tree_list() {
            if tree.path().is_none() && tree.coloncolon_token().is_none() {
                self.bare.extend(
                    group
                        .use_trees()
                        .filter_map(|member| redundant(&member, member.syntax().text_range())),
                );
            }
        } else if let Some(range) = crate::item_span(import.syntax()) {
            self.bare.extend(redundant(&tree, range));
        }
    }

    pub fn finish(self) -> impl Iterator<Item = Candidate> {
        let Self {
            bare, qualified, ..
        } = self;
        bare.into_iter().filter_map(move |import| {
            if qualified
                .get(&import.scope)
                .is_some_and(|names| names.contains(&import.name))
            {
                return None;
            }
            Some(Candidate {
                lint: &LINT,
                range: import.range,
                message: "this import is redundant",
            })
        })
    }
}

enum SelfReference {
    ModuleImport(Scope),
    OtherSyntax,
}

fn self_reference(path: &ast::Path) -> Option<SelfReference> {
    let owner = path.top_path().syntax().parent()?;
    if !ast::UseTree::can_cast(owner.kind()) {
        return Some(SelfReference::OtherSyntax);
    }
    // For use statements Clippy considers only a prefix of the top-level tree
    // on a module item. Paths in block imports and nested trees do not count.
    let import = ast::Use::cast(owner.parent()?)?;
    direct_scope(import.syntax()).map(SelfReference::ModuleImport)
}

fn record(qualified: &mut BTreeMap<Scope, BTreeSet<String>>, scope: Scope, name: &str) {
    let names = qualified.entry(scope).or_default();
    if !names.contains(name) {
        names.insert(name.to_owned());
    }
}

fn direct_scope(node: &SyntaxNode) -> Option<Scope> {
    let owner = node.parent()?;
    if ast::SourceFile::can_cast(owner.kind()) {
        return Some(Scope::Root);
    }
    let module = ast::Module::cast(ast::ItemList::cast(owner)?.syntax().parent()?)?;
    Some(module_scope(&module))
}

fn module_scope(module: &ast::Module) -> Scope {
    Scope::InlineModule(module.syntax().text_range().start())
}

fn bare(tree: &ast::UseTree, scope: Scope, range: TextRange) -> Option<Import> {
    if tree.rename().is_some() || tree.star_token().is_some() || tree.use_tree_list().is_some() {
        return None;
    }
    let path = tree.path()?;
    let name = unqualified(&path)?;
    let name = identifier(name.text()).to_owned();
    if matches!(name.as_str(), "self" | "super" | "crate") {
        return None;
    }
    Some(Import { scope, name, range })
}

fn unqualified(path: &ast::Path) -> Option<ast::NameRef> {
    let segment = path.segment()?;
    if path.qualifier().is_some()
        || path.coloncolon_token().is_some()
        || segment.coloncolon_token().is_some()
    {
        return None;
    }
    segment.name_ref()
}

fn identifier(name: &str) -> &str {
    name.strip_prefix("r#").unwrap_or(name)
}

#[cfg(test)]
#[path = "tests/single_component_path_imports.rs"]
mod tests;

use ra_ap_syntax::ast::HasModuleItem;
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Item, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::wildcard_imports",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

fn ask(range: TextRange) -> Ask {
    Ask {
        span: Span {
            start: range.start().into(),
            end: range.end().into(),
        },
        want: Want::Definition,
    }
}

#[derive(Clone, Copy)]
enum ExportKind {
    Value,
    Module,
}

struct Export {
    name: String,
    kind: ExportKind,
}

struct Module {
    range: TextRange,
    name: String,
    exports: Vec<Export>,
}

struct Reference {
    range: TextRange,
    name: String,
}

pub struct Site {
    range: TextRange,
    module: String,
    resolution: Ask,
}

#[derive(Default)]
pub struct Imports {
    modules: Vec<Module>,
    references: Vec<Reference>,
    sites: Vec<Site>,
}

fn public_export(item: ast::Item) -> Option<Export> {
    let (visibility, name, kind) = match item {
        ast::Item::Const(item) => (item.visibility(), item.name(), ExportKind::Value),
        ast::Item::Enum(item) => (item.visibility(), item.name(), ExportKind::Value),
        ast::Item::Fn(item) => (item.visibility(), item.name(), ExportKind::Value),
        ast::Item::Module(item) => (item.visibility(), item.name(), ExportKind::Module),
        ast::Item::Static(item) => (item.visibility(), item.name(), ExportKind::Value),
        ast::Item::Struct(item) => (item.visibility(), item.name(), ExportKind::Value),
        ast::Item::Union(item) => (item.visibility(), item.name(), ExportKind::Value),
        ast::Item::AsmExpr(_)
        | ast::Item::ExternBlock(_)
        | ast::Item::ExternCrate(_)
        | ast::Item::Impl(_)
        | ast::Item::MacroCall(_)
        | ast::Item::MacroDef(_)
        | ast::Item::MacroRules(_)
        | ast::Item::Trait(_)
        | ast::Item::TypeAlias(_)
        | ast::Item::Use(_) => return None,
    };
    visibility?;
    Some(Export {
        name: name?.text().to_string(),
        kind,
    })
}

impl Imports {
    pub fn observe(&mut self, node: &SyntaxNode) {
        if let Some(module) = ast::Module::cast(node.clone())
            && let (Some(items), Some(name)) = (module.item_list(), module.name())
        {
            let exports = items.items().filter_map(public_export).collect();
            self.modules.push(Module {
                range: module.syntax().text_range(),
                name: name.text().to_string(),
                exports,
            });
            return;
        }
        if let Some(reference) = ast::NameRef::cast(node.clone()) {
            let qualified = reference
                .syntax()
                .ancestors()
                .find_map(ast::Path::cast)
                .is_some_and(|path| path.qualifier().is_some());
            let imported = reference
                .syntax()
                .ancestors()
                .any(|ancestor| ast::Use::can_cast(ancestor.kind()));
            if !qualified && !imported {
                self.references.push(Reference {
                    range: reference.syntax().text_range(),
                    name: reference.text().to_string(),
                });
            }
            return;
        }
        let Some(import) = ast::Use::cast(node.clone()) else {
            return;
        };
        if import.visibility().is_some() {
            return;
        }
        let Some(tree) = import.use_tree() else {
            return;
        };
        if tree.star_token().is_none() || tree.use_tree_list().is_some() {
            return;
        }
        let Some(path) = tree.path() else {
            return;
        };
        let spelling = path.syntax().text().to_string();
        let module = spelling.strip_prefix("crate::").unwrap_or(&spelling);
        if module.is_empty()
            || module.contains("::")
            || module.contains("prelude")
            || module.contains(char::is_whitespace)
        {
            return;
        }
        let range = tree.syntax().text_range();
        self.sites.push(Site {
            range,
            module: module.to_owned(),
            resolution: ask(path.syntax().text_range()),
        });
    }

    fn module_for(&self, site: &Site) -> Option<&Module> {
        self.modules
            .iter()
            .find(|module| module.name == site.module)
    }

    fn usages<'a>(&'a self, module: &'a Module) -> impl Iterator<Item = (Ask, ExportKind)> + 'a {
        self.references.iter().filter_map(move |reference| {
            if module.range.contains_range(reference.range) {
                return None;
            }
            let export = module
                .exports
                .iter()
                .find(|export| export.name == reference.name)?;
            Some((ask(reference.range), export.kind))
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<(TextRange, Ask)> {
        self.sites
            .iter()
            .filter_map(|site| {
                let module = self.module_for(site)?;
                Some(
                    std::iter::once((site.range, site.resolution))
                        .chain(self.usages(module).map(|(usage, _)| (site.range, usage))),
                )
            })
            .flatten()
            .collect()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Vec<Candidate> {
        self.sites
            .iter()
            .filter_map(|site| {
                let module = self.module_for(site)?;
                let Some(Definition::Item(Item::Other)) = facts.definition(site.resolution.span)
                else {
                    return None;
                };
                self.usages(module)
                    .any(|(usage, kind)| match kind {
                        ExportKind::Value => {
                            matches!(
                                facts.definition(usage.span),
                                Some(Definition::Item(Item::Value))
                            )
                        },
                        ExportKind::Module => {
                            matches!(
                                facts.definition(usage.span),
                                Some(Definition::Item(Item::Other))
                            )
                        },
                    })
                    .then_some(Candidate {
                        lint: &LINT,
                        range: site.range,
                        message: "usage of wildcard import",
                    })
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "tests/wildcard_imports.rs"]
mod tests;

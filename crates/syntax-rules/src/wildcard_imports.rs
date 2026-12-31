use ra_ap_syntax::ast::HasModuleItem;
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::wildcard_imports",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Spelling {
    Relative,
    CrateQualified,
}

struct Module {
    range: TextRange,
    name: String,
    exports: Vec<String>,
}

struct Reference {
    range: TextRange,
    name: String,
}

pub struct Site {
    range: TextRange,
    module: String,
    spelling: Spelling,
}

#[derive(Default)]
pub struct Imports {
    modules: Vec<Module>,
    references: Vec<Reference>,
    sites: Vec<Site>,
}

fn public_export(item: ast::Item) -> Option<String> {
    let (visibility, name) = match item {
        ast::Item::Const(item) => (item.visibility(), item.name()),
        ast::Item::Enum(item) => (item.visibility(), item.name()),
        ast::Item::Fn(item) => (item.visibility(), item.name()),
        ast::Item::Module(item) => (item.visibility(), item.name()),
        ast::Item::Static(item) => (item.visibility(), item.name()),
        ast::Item::Struct(item) => (item.visibility(), item.name()),
        ast::Item::Union(item) => (item.visibility(), item.name()),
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
    Some(name?.text().to_string())
}

impl Imports {
    pub fn observe(&mut self, node: &SyntaxNode) {
        if !ast::Use::can_cast(node.kind()) {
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
            spelling: if spelling.starts_with("crate::") {
                Spelling::CrateQualified
            } else {
                Spelling::Relative
            },
        });
    }

    /// Collect matching uses only for files containing a candidate import.
    pub fn finish(&mut self, root: &SyntaxNode) {
        if self.sites.is_empty() {
            return;
        }
        for node in root.children() {
            if let Some(module) = ast::Module::cast(node.clone())
                && let (Some(items), Some(name)) = (module.item_list(), module.name())
            {
                if !self.sites.iter().any(|site| site.module == name.text()) {
                    continue;
                }
                let exports = items.items().filter_map(public_export).collect();
                self.modules.push(Module {
                    range: module.syntax().text_range(),
                    name: name.text().to_string(),
                    exports,
                });
            }
        }
        if self.modules.is_empty() {
            return;
        }
        for path in root.descendants().filter_map(ast::Path::cast) {
            let Some(name) = path.as_single_name_ref() else {
                continue;
            };
            if !self
                .modules
                .iter()
                .any(|module| module.exports.iter().any(|export| export == name.text()))
                || path
                    .syntax()
                    .ancestors()
                    .any(|ancestor| ast::Use::can_cast(ancestor.kind()))
            {
                continue;
            }
            self.references.push(Reference {
                range: path.syntax().text_range(),
                name: name.text().to_string(),
            });
        }
    }

    fn usages<'a>(&'a self, site: &'a Site) -> impl Iterator<Item = Ask> + 'a {
        self.modules
            .iter()
            .filter(move |module| module.name == site.module)
            .flat_map(move |module| {
                self.references.iter().filter_map(move |reference| {
                    if module.range.contains_range(reference.range)
                        || !module.exports.contains(&reference.name)
                    {
                        return None;
                    }
                    Some(Ask {
                        span: span(reference.range),
                        want: Want::GlobMember(span(site.range)),
                    })
                })
            })
    }

    pub fn asks(&self) -> impl Iterator<Item = (TextRange, Ask)> + '_ {
        self.sites
            .iter()
            .flat_map(|site| self.usages(site).map(|ask| (site.range, ask)))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts, include: impl Fn(Spelling) -> bool) -> Vec<Candidate> {
        self.sites
            .iter()
            .filter(|site| include(site.spelling))
            .filter(|site| self.usages(site).any(|ask| facts.holds(ask.span, ask.want)))
            .map(|site| Candidate {
                lint: &LINT,
                range: site.range,
                message: "usage of wildcard import",
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "tests/wildcard_imports.rs"]
mod tests;

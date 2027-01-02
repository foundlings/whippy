use ra_ap_syntax::ast::HasModuleItem;
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasAttrs, HasName, HasVisibility},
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
    members: Vec<String>,
}

struct Reference {
    range: TextRange,
    name: String,
}

pub struct Site {
    range: TextRange,
    module: String,
    path: String,
    spelling: Spelling,
    scope: TextRange,
    ancestor: bool,
    test_only: bool,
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

fn item_name(item: ast::Item) -> Option<String> {
    let name = match item {
        ast::Item::Const(item) => item.name(),
        ast::Item::Enum(item) => item.name(),
        ast::Item::Fn(item) => item.name(),
        ast::Item::Module(item) => item.name(),
        ast::Item::Static(item) => item.name(),
        ast::Item::Struct(item) => item.name(),
        ast::Item::Union(item) => item.name(),
        ast::Item::TypeAlias(item) => item.name(),
        ast::Item::Trait(item) => item.name(),
        ast::Item::AsmExpr(_)
        | ast::Item::ExternBlock(_)
        | ast::Item::ExternCrate(_)
        | ast::Item::Impl(_)
        | ast::Item::MacroCall(_)
        | ast::Item::MacroDef(_)
        | ast::Item::MacroRules(_)
        | ast::Item::Use(_) => return None,
    };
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
        let ancestor = spelling == "super"
            || spelling.starts_with("super::")
            || spelling.starts_with("crate::");
        if module.is_empty()
            || (!ancestor && module.contains("::"))
            || module.contains("prelude")
            || module.contains(char::is_whitespace)
        {
            return;
        }
        let range = tree.syntax().text_range();
        let scope = node
            .ancestors()
            .filter_map(ast::Module::cast)
            .next()
            .map_or_else(
                || node.ancestors().last().map_or(range, |root| root.text_range()),
                |module| module.syntax().text_range(),
            );
        let test_only = node
            .ancestors()
            .filter_map(ast::Module::cast)
            .any(|module| {
                module.attrs().any(|attribute| {
                    attribute.syntax().text().to_string().contains("cfg(test)")
                })
            });
        self.sites.push(Site {
            range,
            module: module.rsplit("::").next().unwrap_or(module).to_owned(),
            path: spelling,
            spelling: if spelling.starts_with("crate::") {
                Spelling::CrateQualified
            } else {
                Spelling::Relative
            },
            scope,
            ancestor,
            test_only,
        });
    }

    /// Collect matching uses only for files containing a candidate import.
    pub fn finish(&mut self, root: &SyntaxNode) {
        if self.sites.is_empty() {
            return;
        }
        self.modules.push(Module {
            range: root.text_range(),
            name: String::new(),
            exports: root.children().filter_map(ast::Item::cast).filter_map(public_export).collect(),
            members: root.children().filter_map(ast::Item::cast).filter_map(item_name).collect(),
        });
        for node in root.descendants() {
            if let Some(module) = ast::Module::cast(node)
                && let (Some(items), Some(name)) = (module.item_list(), module.name())
            {
                let exports = items.items().filter_map(public_export).collect();
                let members = items.items().filter_map(item_name).collect();
                self.modules.push(Module {
                    range: module.syntax().text_range(),
                    name: name.text().to_string(),
                    exports,
                    members,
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
                .any(|module| {
                    module.exports.iter().any(|export| export == name.text())
                        || module.members.iter().any(|member| member == name.text())
                })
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
        if site.ancestor {
            return self.ancestor_usages(site);
        }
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

    fn ancestor_usages<'a>(&'a self, site: &'a Site) -> impl Iterator<Item = Ask> + 'a {
        let names = self.ancestor_names(site);
        self.references.iter().filter_map(move |reference| {
            let in_scope = self.scope_for(reference.range) == Some(site.scope);
            let shadowed = self.modules.iter().any(|module| {
                module.range == site.scope && module.members.contains(&reference.name)
            });
            (in_scope
                && !site.test_only
                && !shadowed
                && names.iter().any(|name| name == &reference.name))
            .then_some(Ask {
                span: span(reference.range),
                want: Want::GlobMember(span(site.range)),
            })
        })
    }

    fn scope_for(&self, range: TextRange) -> Option<TextRange> {
        self.modules
            .iter()
            .filter(|module| module.range.contains_range(range))
            .min_by_key(|module| u32::from(module.range.len()))
            .map(|module| module.range)
    }

    fn ancestor_names(&self, site: &Site) -> Vec<String> {
        let scope = self.modules.iter().find(|module| module.range == site.scope);
        let Some(scope) = scope else {
            return Vec::new();
        };
        let parts: Vec<_> = site.path.split("::").collect();
        let skip = parts.iter().take_while(|part| **part == "super").count();
        let mut target = scope;
        if parts.first() == Some(&"crate") {
            let Some(crate_root) = self
                .modules
                .iter()
                .find(|module| module.name.is_empty())
            else {
                return Vec::new();
            };
            target = crate_root;
        }
        for _ in 0..skip {
            let Some(parent) = self.modules.iter().filter(|module| module.range != target.range && module.range.contains_range(target.range)).min_by_key(|module| u32::from(module.range.len())) else {
                return Vec::new();
            };
            target = parent;
        }
        if skip == 0 && parts.first() != Some(&"crate") {
            return Vec::new();
        }
        let first = usize::from(parts.first() == Some(&"crate"));
        let remainder = parts.iter().skip(skip + first).copied();
        for segment in remainder {
            let Some(child) = self.modules.iter().filter(|module| module.name == segment && target.range.contains_range(module.range)).min_by_key(|module| u32::from(module.range.len())) else {
                return Vec::new();
            };
            target = child;
        }
        target.members.clone()
    }

    #[must_use]
    pub fn ancestor_edits(&self, facts: &Facts) -> Vec<(Candidate, String)> {
        self.sites
            .iter()
            .filter(|site| site.ancestor)
            .filter_map(|site| {
                let mut names: Vec<_> = self.ancestor_usages(site)
                    .filter(|ask| facts.holds(ask.span, ask.want))
                    .filter_map(|ask| self.references.iter().find(|reference| span(reference.range) == ask.span).map(|reference| reference.name.clone()))
                    .collect();
                names.sort();
                names.dedup();
                let [name] = names.as_slice() else {
                    return None;
                };
                Some((Candidate {
                    lint: &LINT,
                    range: site.range,
                    message: "usage of wildcard import",
                }, format!("{}::{name}", site.path)))
            })
            .collect()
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

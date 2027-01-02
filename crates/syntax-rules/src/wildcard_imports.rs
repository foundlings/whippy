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

struct LocalSite {
    range: TextRange,
    function: TextRange,
    module: String,
    target: String,
}

#[derive(Default)]
pub struct Imports {
    modules: Vec<Module>,
    references: Vec<Reference>,
    sites: Vec<Site>,
    ancestors: Vec<Ancestor>,
    local_sites: Vec<LocalSite>,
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
        if tree.use_tree_list().is_some() {
            let Some(function) = tree.syntax().ancestors().find_map(ast::Fn::cast) else {
                return;
            };
            let Some(module) = tree.syntax().ancestors().find_map(ast::Module::cast) else {
                return;
            };
            if import.visibility().is_some() {
                return;
            }
            if let Some(prefix) = tree.path().map(|path| path.syntax().text().to_string()) {
                Self::collect_local_leaves(
                    &tree,
                    &prefix,
                    function.syntax().text_range(),
                    module.name().map(|name| name.text().to_string()).unwrap_or_default(),
                    &mut self.local_sites,
                );
            }
            return;
        }
        if tree.star_token().is_none() || tree.use_tree_list().is_some() {
            return;
        }
        let Some(path) = tree.path() else {
            return;
        };
        let spelling: String = path
            .syntax()
            .text()
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect();
        if let Some(ancestor) = Ancestor::lower(&tree, &spelling) {
            self.ancestors.push(ancestor);
            return;
        }
        let module = spelling.strip_prefix("crate::").unwrap_or(&spelling);
        if module.is_empty()
            || module.contains("::")
            || module.contains("prelude")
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

    fn collect_local_leaves(
        tree: &ast::UseTree,
        prefix: &str,
        function: TextRange,
        module: String,
        output: &mut Vec<LocalSite>,
    ) {
        if let Some(list) = tree.use_tree_list() {
            for child in list.use_trees() {
                let child_prefix = child
                    .path()
                    .map(|path| format!("{prefix}::{}", path.syntax().text()))
                    .unwrap_or_else(|| prefix.to_owned());
                Self::collect_local_leaves(&child, &child_prefix, function, module.clone(), output);
            }
        } else if tree.star_token().is_some() {
            output.push(LocalSite {
                range: tree.syntax().text_range(),
                function,
                module,
                target: prefix.to_owned(),
            });
        }
    }

    /// Collect matching uses only for files containing a candidate import.
    pub fn finish(&mut self, root: &SyntaxNode) {
        if self.sites.is_empty() && self.local_sites.is_empty() {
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
        for node in root.descendants().filter_map(ast::Module::cast) {
            let Some(items) = node.item_list() else {
                continue;
            };
            let Some(name) = node.name() else {
                continue;
            };
            if self.local_sites.iter().any(|site| {
                site.target.rsplit("::").next() == Some(name.text())
            }) {
                self.modules.push(Module {
                    range: node.syntax().text_range(),
                    name: name.text().to_string(),
                    exports: items.items().filter_map(public_export).collect(),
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
            .chain(
                self.ancestors
                    .iter()
                    .flat_map(|site| site.calls.iter().map(|ask| (site.range, *ask))),
            )
            .chain(self.local_asks())
    }

    fn local_asks(&self) -> impl Iterator<Item = (TextRange, Ask)> + '_ {
        self.local_sites.iter().flat_map(|site| {
            let target = site.target.rsplit("::").next().unwrap_or(&site.target);
            let Some(module) = self.modules.iter().find(|module| module.name == target) else {
                return Vec::new().into_iter();
            };
            let _owning_module = &site.module;
            self.references
                .iter()
                .filter(|reference| {
                    site.function.contains_range(reference.range)
                        && module.exports.contains(&reference.name)
                        && self.local_sites.iter().filter(|sibling| {
                            sibling.function == site.function
                                && self.modules.iter().any(|candidate| {
                                    candidate.name
                                        == sibling.target.rsplit("::").next().unwrap_or(&sibling.target)
                                        && candidate.exports.contains(&reference.name)
                                })
                        }).count() == 1
                })
                .map(|reference| {
                    (
                        site.range,
                        Ask {
                            span: span(reference.range),
                            want: Want::GlobMember(span(site.range)),
                        },
                    )
                })
                .collect::<Vec<_>>()
                .into_iter()
        })
    }

    #[must_use]
    pub fn ancestor_edits(&self, facts: &Facts) -> Vec<(Candidate, &str)> {
        self.ancestors
            .iter()
            .filter(|site| site.calls.iter().any(|ask| facts.holds(ask.span, ask.want)))
            .map(|site| {
                (
                    Candidate {
                        lint: &LINT,
                        range: site.range,
                        message: "usage of wildcard import",
                    },
                    site.replacement.as_str(),
                )
            })
            .collect()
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
            .chain(self.local_sites.iter().filter_map(|site| {
                self.local_asks()
                    .any(|(range, ask)| range == site.range && facts.holds(ask.span, ask.want))
                    .then_some(Candidate {
                        lint: &LINT,
                        range: site.range,
                        message: "usage of wildcard import",
                    })
            }))
            .collect()
    }
}

struct Ancestor {
    range: TextRange,
    replacement: String,
    calls: Vec<Ask>,
}

impl Ancestor {
    fn lower(tree: &ast::UseTree, path: &str) -> Option<Self> {
        if !(path == "super" || path.starts_with("super::") || path.starts_with("crate::"))
            || path.contains("prelude")
            || tree
                .syntax()
                .descendants_with_tokens()
                .any(|t| t.kind() == ra_ap_syntax::SyntaxKind::COMMENT)
        {
            return None;
        }
        let scope = ast::ItemList::cast(tree.syntax().parent()?.parent()?)?;
        let mut modules = scope.syntax().ancestors().filter_map(ast::Module::cast);
        let current = modules.next()?;
        let mut parents = Vec::new();
        for module in modules {
            if module.attrs().any(|attr| crate::is_test_cfg(&attr)) {
                return None;
            }
            parents.push(module);
        }
        if current.attrs().any(|attr| crate::is_test_cfg(&attr)) {
            return None;
        }
        let mut segments = path.split("::").peekable();
        let mut depth = 0;
        while segments.next_if_eq(&"super").is_some() {
            depth += 1;
        }
        if depth == 0 {
            segments.next_if_eq(&"crate")?;
            depth = parents.len() + 1;
        }
        for part in segments {
            depth = depth.checked_sub(1)?;
            if parents.get(depth.checked_sub(1)?)?.name()?.text() != part {
                return None;
            }
        }
        let target = parents.get(depth.checked_sub(1)?)?.item_list()?;
        let names: std::collections::BTreeSet<_> = target
            .items()
            .filter_map(|item| match item {
                ast::Item::Fn(f) if f.visibility().is_none() => Some(f.name()?.text().to_string()),
                _ => None,
            })
            .collect();
        if names.is_empty()
            || scope
                .items()
                .filter(|item| matches!(item, ast::Item::Use(_)))
                .count()
                != 1
        {
            return None;
        }
        let mut calls = Vec::new();
        let mut member = None;
        let range = tree.syntax().text_range();
        for item in scope.items() {
            let function = match item {
                ast::Item::Fn(f) => f,
                ast::Item::Use(_) | ast::Item::Module(_) => continue,
                _ => return None,
            };
            if names.contains(function.name()?.text()) {
                return None;
            }
            for call in function
                .syntax()
                .descendants()
                .filter_map(ast::CallExpr::cast)
            {
                let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
                    continue;
                };
                let called = callee.path()?;
                let Some(name) = called.as_single_name_ref() else {
                    continue;
                };
                let Some(name) = names.get(name.text()) else {
                    continue;
                };
                if member.is_some_and(|previous| previous != name) {
                    return None;
                }
                member = Some(name);
                calls.push(Ask {
                    span: span(called.syntax().text_range()),
                    want: Want::GlobMember(span(range)),
                });
            }
        }
        let member = member?;
        // Replacing a glob with a single name must preserve every other use.
        // Unknown paths and macro tokens may also depend on this import.
        for item in scope.items() {
            if let ast::Item::Fn(function) = item {
                for node in function.syntax().descendants() {
                    if ast::MacroCall::can_cast(node.kind()) || ast::Use::can_cast(node.kind()) {
                        return None;
                    }
                    if let Some(path) = ast::Path::cast(node)
                        && path.as_single_name_ref()?.text() != member.as_str()
                    {
                        return None;
                    }
                }
            }
        }
        Some(Self {
            range,
            replacement: format!("{path}::{member}"),
            calls,
        })
    }
}

#[cfg(test)]
#[path = "tests/wildcard_imports.rs"]
mod tests;

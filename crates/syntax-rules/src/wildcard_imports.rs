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

#[derive(Default)]
pub struct Imports {
    modules: Vec<Module>,
    references: Vec<Reference>,
    sites: Vec<Site>,
    ancestors: Vec<Ancestor>,
    local_sites: Vec<Ancestor>,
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
        if let Some(scope) = import.syntax().parent().and_then(ast::StmtList::cast) {
            if let Some(list) = tree.use_tree_list() {
                if !tree.path().is_some_and(|p| p.syntax().text() == "self") {
                    return;
                }
                let Some(owner) = scope.syntax().ancestors().find_map(ast::ItemList::cast) else {
                    return;
                };
                let leaves = list
                    .use_trees()
                    .filter_map(|child| local_leaf(&child, scope.syntax(), owner.syntax(), true))
                    .collect::<Vec<_>>();
                for leaf in &leaves {
                    if leaf.calls.iter().any(|call| {
                        leaves.iter().any(|other| {
                            other.range != leaf.range
                                && other.calls.iter().any(|sibling| sibling.span == call.span)
                        })
                    }) {
                        return;
                    }
                }
                self.local_sites.extend(leaves);
                return;
            }
            if tree.star_token().is_some()
                && let Some(site) = reexport(&tree, &scope)
            {
                self.local_sites.push(site);
                return;
            }
            if tree.star_token().is_some()
                && tree
                    .path()
                    .is_some_and(|p| p.syntax().text().to_string().contains(char::is_whitespace))
            {
                if let Some(root) = scope.syntax().ancestors().last()
                    && let Some(site) = local_leaf(&tree, scope.syntax(), &root, false)
                {
                    self.local_sites.push(site);
                }
                return;
            }
        }
        if tree.star_token().is_none() || tree.use_tree_list().is_some() {
            return;
        }
        let Some(path) = tree.path() else {
            return;
        };
        let spelling = path.syntax().text().to_string();
        if let Some(ancestor) = Ancestor::lower(&tree, &spelling) {
            self.ancestors.push(ancestor);
            return;
        }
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
            .chain(
                self.ancestors
                    .iter()
                    .chain(&self.local_sites)
                    .flat_map(|site| site.calls.iter().map(|ask| (site.range, *ask))),
            )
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
    pub fn local_edit(&self, range: TextRange) -> Option<&str> {
        self.local_sites
            .iter()
            .find(|site| site.range == range)
            .map(|site| site.replacement.as_str())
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
            .chain(
                self.local_sites
                    .iter()
                    .filter(|site| {
                        include(Spelling::CrateQualified)
                            && site.calls.iter().all(|ask| facts.holds(ask.span, ask.want))
                    })
                    .map(|site| Candidate {
                        lint: &LINT,
                        range: site.range,
                        message: "usage of wildcard import",
                    }),
            )
            .collect()
    }
}

/// Restrict import edits to direct functions. Replacing a glob must not
/// silently drop a trait method, a macro or a second referenced member.
fn local_leaf(
    tree: &ast::UseTree,
    scope: &SyntaxNode,
    owner: &SyntaxNode,
    nested: bool,
) -> Option<Ancestor> {
    tree.star_token()?;
    let path = tree.path()?;
    let name = path.segment()?.name_ref()?;
    // The replacement uses the module path. Trivia between the final
    // separator and the star belongs to the replaced range.
    if name.text().contains("prelude") {
        return None;
    }
    if nested {
        if path.qualifier().is_some() {
            return None;
        }
    } else if path.qualifier()?.syntax().text() != "crate" {
        return None;
    }
    let mut targets = owner
        .children()
        .filter_map(ast::Module::cast)
        .filter(|m| m.name().is_some_and(|n| n.text() == name.text()));
    let module = targets.next()?.item_list()?;
    if targets.next().is_some() {
        return None;
    }
    let mut exports = std::collections::BTreeSet::new();
    for item in module.items() {
        let ast::Item::Fn(function) = item else {
            return None;
        };
        if function.visibility().is_some() {
            exports.insert(function.name()?.text().to_string());
        }
    }
    let mut used = None;
    let mut calls = Vec::new();
    let range = tree.syntax().text_range();
    for node in scope.descendants() {
        if ast::MacroCall::can_cast(node.kind()) {
            return None;
        }
        let Some(reference) = ast::Path::cast(node) else {
            continue;
        };
        if let Some(import) = reference.syntax().ancestors().find_map(ast::UseTree::cast) {
            if import.star_token().is_none() && import.use_tree_list().is_none() {
                return None;
            }
            continue;
        }
        let Some(member) = reference.as_single_name_ref() else {
            continue;
        };
        if !exports.contains(member.text()) {
            continue;
        }
        let callee = ast::PathExpr::cast(reference.syntax().parent()?)?;
        let call = ast::CallExpr::cast(callee.syntax().parent()?)?;
        if call.expr()?.syntax() != callee.syntax() {
            return None;
        }
        if used
            .as_ref()
            .is_some_and(|old: &String| old != member.text())
        {
            return None;
        }
        used = Some(member.text().to_string());
        calls.push(Ask {
            span: span(reference.syntax().text_range()),
            want: Want::GlobMember(span(range)),
        });
    }
    let member = used?;
    Some(Ancestor {
        range,
        calls,
        replacement: format!("{}::{member}", path.syntax().text()),
    })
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

// Resolve each use against the inner glob's module. The outer module
// reexports the definition but does not own it.
fn reexport(tree: &ast::UseTree, scope: &ast::StmtList) -> Option<Ancestor> {
    let path = tree.path()?;
    if path.qualifier()?.syntax().text() != "crate" {
        return None;
    }
    let name = path.segment()?.name_ref()?;
    if name.text().contains("prelude") {
        return None;
    }
    let root = scope.syntax().ancestors().last()?;
    let mut modules = root
        .children()
        .filter_map(ast::Module::cast)
        .filter(|m| m.name().is_some_and(|n| n.text() == name.text()));
    let items = modules.next()?.item_list()?;
    if modules.next().is_some() {
        return None;
    }
    let mut exports = std::collections::BTreeMap::new();
    for item in items.items() {
        let ast::Item::Use(import) = item else {
            if matches!(
                item,
                ast::Item::Trait(_)
                    | ast::Item::MacroCall(_)
                    | ast::Item::MacroRules(_)
                    | ast::Item::TypeAlias(_)
            ) || public_export(item).is_some()
            {
                return None;
            }
            continue;
        };
        if import.visibility().is_none() {
            continue;
        }
        let glob = import.use_tree()?;
        glob.star_token()?;
        let child = glob.path()?;
        if child.qualifier()?.syntax().text() != "self" {
            return None;
        }
        let child_name = child.segment()?.name_ref()?;
        let mut children = items
            .items()
            .filter_map(|i| ast::Module::cast(i.syntax().clone()))
            .filter(|m| m.name().is_some_and(|n| n.text() == child_name.text()));
        let members = children.next()?.item_list()?;
        if children.next().is_some() {
            return None;
        }
        for member in members.items() {
            if !matches!(&member, ast::Item::Fn(_) | ast::Item::Enum(_))
                && !matches!(&member, ast::Item::Struct(s) if s.field_list().is_none())
            {
                return None;
            }
            if exports
                .insert(public_export(member)?, span(glob.syntax().text_range()))
                .is_some()
            {
                return None;
            }
        }
    }
    if exports.is_empty() {
        return None;
    }
    let mut calls = Vec::new();
    let mut names = Vec::new();
    for node in scope.syntax().descendants() {
        if ast::MacroCall::can_cast(node.kind()) {
            return None;
        }
        let Some(reference) = ast::Path::cast(node) else {
            continue;
        };
        let Some(member) = reference.as_single_name_ref() else {
            continue;
        };
        let Some(&origin) = exports.get(member.text()) else {
            continue;
        };
        if reference
            .syntax()
            .ancestors()
            .any(|n| ast::Use::can_cast(n.kind()))
        {
            return None;
        }
        calls.push(Ask {
            span: span(reference.syntax().text_range()),
            want: Want::GlobMember(origin),
        });
        let text = member.text().to_string();
        if !names.contains(&text) {
            names.push(text);
        }
    }
    let suffix = match names.as_slice() {
        [] => return None,
        [one] => one.to_owned(),
        _ => format!("{{{}}}", names.join(", ")),
    };
    Some(Ancestor {
        range: tree.syntax().text_range(),
        calls,
        replacement: format!("{}::{suffix}", path.syntax().text()),
    })
}

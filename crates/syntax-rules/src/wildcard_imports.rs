use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast::{self, HasName, HasVisibility}};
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

struct Site {
    range: TextRange,
    module: String,
    resolution: Ask,
}

impl Site {
    fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Some(Definition::Item(Item::Other)) = facts.definition(self.resolution.span) else {
            return None;
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "usage of wildcard import",
        })
    }
}

#[derive(Default)]
pub struct Imports {
    modules: Vec<String>,
    sites: Vec<Site>,
}

impl Imports {
    pub fn observe(&mut self, node: &SyntaxNode) {
        if let Some(module) = ast::Module::cast(node.clone())
            && module.item_list().is_some()
            && let Some(name) = module.name()
        {
            self.modules.push(name.text().to_string());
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
        let Some(module) = spelling.strip_prefix("crate::") else {
            return;
        };
        if module.contains("::") || module.contains(char::is_whitespace) {
            return;
        }
        let range = tree.syntax().text_range();
        self.sites.push(Site {
            range,
            module: module.to_owned(),
            resolution: ask(path.syntax().text_range()),
        });
    }

    #[must_use]
    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        self.sites
            .iter()
            .filter(|site| self.modules.iter().any(|module| module == &site.module))
            .map(|site| site.resolution)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Vec<Candidate> {
        self.sites
            .iter()
            .filter(|site| self.modules.iter().any(|module| module == &site.module))
            .filter_map(|site| site.check(facts))
            .collect()
    }
}

#[cfg(test)]
#[path = "tests/wildcard_imports.rs"]
mod tests;

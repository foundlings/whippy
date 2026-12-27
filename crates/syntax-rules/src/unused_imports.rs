use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Item, Span, Want};
use whippy_levels::{Lint, Level};

static LINT: Lint<'static> = Lint {
    name: "unused_imports",
    groups: &["unused"],
    default: Level::Warn,
};

fn definition(range: TextRange) -> Ask {
    Ask {
        span: Span {
            start: range.start().into(),
            end: range.end().into(),
        },
        want: Want::Definition,
    }
}

/// The primary location is the first unused leaf in a use statement.
pub struct Import(Vec<TextRange>);

impl Import {
    #[must_use]
    pub fn target(&self) -> Option<(TextRange, &'static Lint<'static>)> {
        self.0.first().map(|range| (*range, &LINT))
    }
    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        self.0.iter().map(|range| definition(*range)).collect()
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let range = self.0.iter().find(|range| {
            matches!(
                facts.definition(definition(**range).span),
                Some(Definition::Item(Item::Value))
            )
        })?;
        Some(Candidate {
            lint: &LINT,
            range: *range,
            message: "unused import",
        })
    }
}

#[derive(Default)]
pub enum Imports {
    #[default]
    Empty,
    Private(Vec<ast::Use>),
    External,
}

impl Imports {
    pub fn observe(&mut self, node: &SyntaxNode) {
        if matches!(self, Self::External) {
            return;
        }
        if (ast::Module::can_cast(node.kind())
            && ast::Module::cast(node.clone()).is_some_and(|m| m.semicolon_token().is_some()))
            || (ast::MacroCall::can_cast(node.kind())
                && ast::MacroCall::cast(node.clone())
                    .and_then(|m| m.path())
                    .and_then(|path| path.segment())
                    .and_then(|s| s.name_ref())
                    .is_some_and(|n| n.text() == "include"))
        {
            *self = Self::External;
        } else if ast::Use::can_cast(node.kind())
            && node
                .parent()
                .is_some_and(|p| ast::SourceFile::can_cast(p.kind()))
            && let Some(item) = ast::Use::cast(node.clone())
            && item.visibility().is_none()
        {
            match self {
                Self::Empty => *self = Self::Private(vec![item]),
                Self::Private(list) => list.push(item),
                Self::External => {},
            }
        }
    }

    #[must_use]
    pub fn finish(self, text: &str) -> Vec<Import> {
        let Self::Private(items) = self else {
            return Vec::new();
        };
        // Count spellings conservatively, including macro input and format captures.
        let mut words = std::collections::HashMap::new();
        for word in text
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .filter(|w| !w.is_empty())
        {
            words
                .entry(word)
                .and_modify(|unique| *unique = false)
                .or_insert(true);
        }
        items
            .into_iter()
            .filter_map(|item| {
                let ranges = item
                    .syntax()
                    .descendants()
                    .filter_map(ast::UseTree::cast)
                    .filter_map(|tree| {
                        if tree.use_tree_list().is_some()
                            || tree.star_token().is_some()
                            || tree.rename().is_some()
                        {
                            return None;
                        }
                        let name = tree.path()?.segment()?.name_ref()?;
                        let spelling = name.text();
                        if spelling == "self"
                            || spelling.starts_with("r#")
                            || words.get(spelling) != Some(&true)
                        {
                            return None;
                        }
                        Some(tree.syntax().text_range())
                    })
                    .collect::<Vec<_>>();
                (!ranges.is_empty()).then_some(Import(ranges))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "tests/unused_imports.rs"]
mod tests;

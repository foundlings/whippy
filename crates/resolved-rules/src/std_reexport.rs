//! Match a direct written path once, then require the standard crate and item identity.
use crate::{std_instead_of_alloc as alloc_rule, std_instead_of_core as core_rule};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::Lint;

enum Destination {
    Core,
    Alloc,
}

pub struct Site {
    pub range: TextRange,
    path: TextRange,
    canonical: &'static str,
    destination: Destination,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let path = ast::Path::cast(node.clone())?;
        let parent = node.parent()?;
        if !ast::PathType::can_cast(parent.kind()) {
            let tree = ast::UseTree::cast(parent)?;
            if tree.use_tree_list().is_some()
                || tree.star_token().is_some()
                || tree.rename().is_some()
                || !ast::Use::can_cast(tree.syntax().parent()?.kind())
            {
                return None;
            }
        }
        let mut segments = path.segments();
        let root = segments.next()?.name_ref()?;
        if root.text() != "std" {
            return None;
        }
        let module = segments.next()?.name_ref()?;
        let item = segments.next()?.name_ref()?;
        if segments.next().is_some() {
            return None;
        }
        let (canonical, destination) =
            if let Some(name) = core_rule::canonical(module.text(), item.text()) {
                (name, Destination::Core)
            } else {
                (
                    alloc_rule::canonical(module.text(), item.text())?,
                    Destination::Alloc,
                )
            };
        Some(Self {
            range: root.syntax().text_range(),
            path: node.text_range(),
            canonical,
            destination,
        })
    }

    #[must_use]
    pub fn lint(&self) -> &'static Lint<'static> {
        match self.destination {
            Destination::Core => &core_rule::LINT,
            Destination::Alloc => &alloc_rule::LINT,
        }
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.path, Want::StdReexport)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        let (message, replacement) = match self.destination {
            Destination::Core => (core_rule::MESSAGE, "core"),
            Destination::Alloc => (alloc_rule::MESSAGE, "alloc"),
        };
        let resolved = facts.listed_for(self.ask())?;
        if resolved.strip_prefix(replacement)?.strip_prefix("::")? != self.canonical {
            return None;
        }
        Some((
            Candidate {
                lint: self.lint(),
                range: self.range,
                message,
            },
            crate::SourceEdit {
                range: self.range,
                replacement: replacement.to_owned(),
            },
        ))
    }
}

#[cfg(test)]
#[path = "tests/std_reexport.rs"]
mod tests;

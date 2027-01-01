//! Shared `ref` bindings whose referent is already a shared reference.
use ra_ap_syntax::{ast::HasName, SyntaxKind, AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ref_binding_to_reference",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    pub edits: Vec<crate::SourceEdit>,
    pub spans: Vec<TextRange>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let binding = ast::IdentPat::cast(node.clone())?;
        binding.ref_token()?;
        let name = binding.name()?;
        let range = binding.syntax().text_range();
        let mut edits = vec![crate::SourceEdit {
            range,
            replacement: name.text().to_string(),
        }];
        if binding.mut_token().is_some() || binding.at_token().is_some() {
            return None;
        }
        let owner = node.ancestors().find(|n| {
            ast::MatchArm::can_cast(n.kind())
                || ast::ClosureExpr::can_cast(n.kind())
                || ast::Fn::can_cast(n.kind())
        })?;
        for token in owner
            .descendants_with_tokens()
            .filter_map(|n| n.into_token())
            .filter(|t| {
                t.kind() == SyntaxKind::IDENT
                    && t.text() == name.text()
                    && t.text_range().start() >= range.end()
            })
        {
            let parent = token.parent()?;
            let path = parent.ancestors().find_map(ast::PathExpr::cast);
            let deref = if ast::TokenTree::can_cast(parent.kind()) {
                None
            } else {
                let path = path?;
                if path.syntax().text_range() != token.text_range() {
                    return None;
                }
                path.syntax()
                    .parent()
                    .and_then(ast::PrefixExpr::cast)
                    .filter(|prefix| prefix.op_kind() == Some(ast::UnaryOp::Deref))
            };
            edits.push(if let Some(prefix) = deref {
                crate::SourceEdit {
                    range: prefix.syntax().text_range(),
                    replacement: name.text().to_string(),
                }
            } else {
                crate::SourceEdit {
                    range: token.text_range(),
                    replacement: format!("&{}", name.text()),
                }
            });
        }
        if edits.len() == 1 {
            return None;
        }
        let spans = vec![range];
        Some(Self {
            range,
            edits,
            spans,
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::ReferenceBinding)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.answer(self.ask().span, Want::ReferenceBinding) == Some(&Answer::Holds(true)))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "this pattern creates a reference to a reference",
            })
    }
}

#[cfg(test)]
#[path = "tests/ref_binding_to_reference.rs"]
mod tests;

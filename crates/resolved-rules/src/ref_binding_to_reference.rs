//! Shared `ref` bindings whose referent is already a shared reference.
use ra_ap_syntax::{AstNode, NodeOrToken, SyntaxNode, TextRange, ast};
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
        if let Some(owner) = node.ancestors().find(|ancestor| {
            ast::Fn::can_cast(ancestor.kind()) || ast::ClosureExpr::can_cast(ancestor.kind())
        }) {
            for path in owner.descendants().filter_map(ast::PathExpr::cast) {
                if path
                    .path()
                    .and_then(|path| path.segment())
                    .and_then(|segment| segment.name_ref())
                    .is_none_or(|written| written.text() != name.text())
                {
                    continue;
                }
                let path_range = path.syntax().text_range();
                let parent = path.syntax().parent();
                let dereference = parent
                    .as_ref()
                    .and_then(|parent| ast::PrefixExpr::cast(parent.clone()))
                    .filter(|prefix| {
                        prefix.op_kind() == Some(ast::UnaryOp::Deref)
                            && prefix.expr().is_some_and(|expr| expr.syntax() == path.syntax())
                    });
                if let Some(prefix) = dereference {
                    edits.push(crate::SourceEdit {
                        range: prefix.syntax().text_range(),
                        replacement: path.syntax().text().to_string(),
                    });
                } else {
                    edits.push(crate::SourceEdit {
                        range: path_range,
                        replacement: format!("&{}", path.syntax().text()),
                    });
                }
            }
            for call in owner.descendants().filter_map(ast::MacroCall::cast) {
                if let Some(tree) = call.token_tree() {
                    for token in tree.syntax().descendants_with_tokens().filter_map(|element| {
                        match element {
                            NodeOrToken::Token(token) => Some(token),
                            NodeOrToken::Node(_) => None,
                        }
                    }) {
                        if token.kind() == ra_ap_syntax::SyntaxKind::IDENT
                            && token.text() == name.text()
                        {
                            let start = token.text_range().start();
                            let range = TextRange::empty(start);
                            edits.push(crate::SourceEdit {
                                range,
                                replacement: format!("&{}", token.text()),
                            });
                        }
                    }
                }
            }
        }
        let spans = edits.iter().map(|edit| edit.range).collect();
        Some(Self { range, edits, spans })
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

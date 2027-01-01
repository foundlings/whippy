//! Detect a rooted literal passed to the standard `PathBuf::push` method.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::path_buf_push_overwrite",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    question: Ask,
    replacement: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if node
            .ancestors()
            .any(|ancestor| ast::MacroCall::can_cast(ancestor.kind()) || ast::MacroRules::can_cast(ancestor.kind()))
        {
            return None;
        }
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "push" {
            return None;
        }
        let mut args = call.arg_list()?.args();
        let argument = args.next()?;
        if args.next().is_some() {
            return None;
        }
        let ast::Expr::Literal(literal) = argument else {
            return None;
        };
        let ast::LiteralKind::String(value) = literal.kind() else {
            return None;
        };
        let value = value.value().ok()?;
        if !value.starts_with('/') {
            return None;
        }
        let replacement = format!("{:?}", value.trim_start_matches(['/', '\\']));
        let range = literal.syntax().text_range();
        Some(Self {
            range,
            question: crate::ask(call.syntax().text_range(), Want::PathBufferPush),
            replacement,
        })
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !matches!(
            facts.answer(self.question.span, Want::PathBufferPush)?,
            Answer::Holds(true)
        ) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "calling `push` with '/' or '\\' (file system root) will overwrite the previous path definition",
            },
            crate::SourceEdit {
                range: self.range,
                replacement: self.replacement.clone(),
            },
        ))
    }
}

#[cfg(test)]
#[path = "tests/path_buf_push_overwrite.rs"]
mod tests;

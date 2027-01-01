//! Raw pointer casts that raise the pointee's required alignment.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use ra_ap_syntax::ast::HasGenericArgs;
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cast_ptr_alignment",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let range = if let Some(cast) = ast::CastExpr::cast(node.clone()) {
            match cast.ty()? {
                ast::Type::PtrType(_) => {},
                ast::Type::PathType(path)
                    if path
                        .syntax()
                        .text()
                        .to_string()
                        .chars()
                        .next()
                        .is_some_and(char::is_uppercase) => {},
                _ => return None,
            }
            node.text_range()
        } else {
            let call = ast::MethodCallExpr::cast(node.clone())?;
            if call.name_ref()?.text() != "cast" {
                return None;
            }
            let arguments = call.generic_arg_list()?.generic_args();
            if arguments.count() != 1 {
                return None;
            }
            node.text_range()
        };
        Some(Self { range })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::PointerAlignment)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String)> {
        let Answer::Listed(message) = facts.answer(self.ask().span, self.ask().want)? else {
            return None;
        };
        let message = message.as_ref()?;
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "pointer cast increases alignment",
            },
            message.clone(),
        ))
    }
}

#[cfg(test)]
#[path = "tests/cast_ptr_alignment.rs"]
mod tests;

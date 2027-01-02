use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::redundant_clone",
    groups: &["clippy::nursery"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    suffix: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if !matches!(
            call.name_ref()?.text(),
            "to_owned" | "to_string" | "to_path_buf" | "to_os_string"
        ) || call.arg_list()?.args().next().is_some()
        {
            return None;
        }
        let parent = call.syntax().parent()?;
        if !ast::RefExpr::can_cast(parent.kind()) {
            return None;
        }
        Some(Self {
            range: call.syntax().text_range(),
            suffix: TextRange::new(
                call.dot_token()?.text_range().start(),
                call.syntax().text_range().end(),
            ),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::BorrowedTemporary)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        facts.holds(self.ask().span, Want::BorrowedTemporary).then(|| {
            (
                Candidate {
                    lint: &LINT,
                    range: self.suffix,
                    message: "redundant clone",
                },
                crate::SourceEdit {
                    range: self.suffix,
                    replacement: String::new(),
                },
            )
        })
    }
}

#[cfg(test)]
#[path = "tests/borrowed_temporary.rs"]
mod tests;

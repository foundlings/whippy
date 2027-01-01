use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::large_types_passed_by_value",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    type_range: TextRange,
    type_text: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let parameter = ast::Param::cast(node.clone())?;
        let ty = parameter.ty()?;
        if matches!(ty, ast::Type::RefType(_)) {
            return None;
        }
        Some(Self {
            range: parameter.syntax().text_range(),
            type_range: ty.syntax().text_range(),
            type_text: ty.syntax().text().to_string(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.type_range, Want::CopyArgumentSize)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String, crate::SourceEdit)> {
        let size = *facts.sizes(self.ask().span)?.first()?;
        const LIMIT: u64 = 256;
        if size <= LIMIT {
            return None;
        }
        let candidate = Candidate {
            lint: &LINT,
            range: self.range,
            message: "large Copy argument passed by value",
        };
        let message = format!(
            "this argument ({size} byte) is passed by value, but might be more efficient if passed by reference (limit: {LIMIT} byte)"
        );
        let edit = crate::SourceEdit {
            range: self.type_range,
            replacement: format!("&{}", self.type_text),
        };
        Some((candidate, message, edit))
    }
}

#[cfg(test)]
#[path = "tests/large_types_passed_by_value.rs"]
mod tests;

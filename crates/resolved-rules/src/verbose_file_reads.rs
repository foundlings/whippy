use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::verbose_file_reads",
    groups: &["clippy::perf"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    question: Ask,
    message: &'static str,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        let name = call.name_ref()?.text();
        let message = match name {
            "read_to_end" => "use of `File::read_to_end`",
            "read_to_string" => "use of `File::read_to_string`",
            _ => return None,
        };
        let receiver = call.receiver()?;
        if !matches!(receiver, ast::Expr::PathExpr(_)) {
            return None;
        }
        let range = call.syntax().text_range();
        Some(Self {
            range,
            question: crate::ask(range, Want::DirectFileRead),
            message,
        })
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.question.span, Want::DirectFileRead),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            range: self.range,
            lint: &LINT,
            message: self.message,
        })
    }
}

#[cfg(test)]
#[path = "tests/verbose_file_reads.rs"]
mod tests;

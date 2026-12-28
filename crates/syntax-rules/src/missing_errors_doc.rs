use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::missing_errors_doc",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Return {
    pub function: TextRange,
    pub written_type: TextRange,
}

impl Return {
    #[must_use]
    pub fn lower(function: &ast::Fn, range: TextRange) -> Option<Self> {
        let ty = function.ret_type()?.ty()?;
        // A named type can be an alias of Result, regardless of its name.
        let mut named = ty;
        while let ast::Type::ParenType(group) = named {
            named = group.ty()?;
        }
        let ast::Type::PathType(path) = named else {
            return None;
        };
        Some(Self {
            function: range,
            written_type: path.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.written_type.start().into(),
                end: self.written_type.end().into(),
            },
            want: Want::ResultReturn,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.question();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            lint: &LINT,
            range: self.function,
            message: "docs for function returning `Result` missing `# Errors` section",
        })
    }
}

#[cfg(test)]
#[path = "tests/missing_errors_doc.rs"]
mod tests;

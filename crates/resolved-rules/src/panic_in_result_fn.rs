use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::panic_in_result_fn",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    primary: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        function.ret_type()?.ty()?;
        if !function.body()?.syntax().text().contains_char('!') {
            return None;
        }
        Some(Self {
            primary: crate::code_range(node),
            range: function.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::PanicInResult)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.question().span, Want::PanicInResult)?,
            Answer::Holds(true)
        )
        .then_some(Candidate {
            range: self.primary,
            lint: &LINT,
            message: "used `panic!()` or assertion in a function that returns `Result`",
        })
    }
}

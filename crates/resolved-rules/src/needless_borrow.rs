use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_borrow",
    groups: &["clippy::style", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

/// A written borrow directly occupying a call argument.
#[derive(Clone, Copy)]
pub struct BorrowArgument {
    pub range: TextRange,
    asked: TextRange,
}

impl BorrowArgument {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let borrow = ast::RefExpr::cast(node.clone())?;
        if borrow.raw_token().is_some() {
            return None;
        }
        let mut argument = node.clone();
        while let Some(parent) = argument
            .parent()
            .filter(|parent| ast::ParenExpr::can_cast(parent.kind()))
        {
            argument = parent;
        }
        let list = ast::ArgList::cast(argument.parent()?)?;
        let call = list.syntax().parent()?;
        (ast::CallExpr::can_cast(call.kind()) || ast::MethodCallExpr::can_cast(call.kind())).then(
            || Self {
                range: crate::code_range(&argument),
                asked: argument.text_range(),
            },
        )
    }

    #[must_use]
    pub fn question(self) -> Ask {
        crate::ask(self.asked, Want::NeedlessBorrow)
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let asked = self.question();
        facts.holds(asked.span, asked.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this expression creates a reference which is immediately dereferenced by the compiler",
        })
    }
}

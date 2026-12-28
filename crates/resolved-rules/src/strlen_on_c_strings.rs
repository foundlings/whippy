use ra_ap_syntax::ast::HasArgList as _;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::strlen_on_c_strings",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: ra_ap_syntax::TextRange,
    question: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        let ast::Expr::PathExpr(path) = call.expr()? else {
            return None;
        };
        if path.path()?.segment()?.name_ref()?.text() != "strlen" {
            return None;
        }
        let args = call.arg_list()?;
        let mut arguments = args.args();
        let argument = arguments.next()?;
        if arguments.next().is_some() {
            return None;
        }
        let ast::Expr::MethodCallExpr(pointer) = argument else {
            return None;
        };
        if pointer.name_ref()?.text() != "as_ptr" {
            return None;
        }
        Some(Self {
            range: call.syntax().text_range(),
            question: crate::ask(call.syntax().text_range(), Want::CStringLength),
        })
    }

    #[must_use]
    pub fn question(self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.question.span, self.question.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "using libc::strlen on a CStr or CString value",
            })
    }
}

#[path = "tests/strlen_on_c_strings.rs"]
#[cfg(test)]
mod tests;

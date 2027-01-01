use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, ReturnContainer, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unwrap_in_result",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    method: Method,
}

#[derive(Clone, Copy)]
enum Method {
    Unwrap,
    Expect,
}
impl Site {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let name = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            call.name_ref()?
        } else {
            let ast::Expr::PathExpr(path) = ast::CallExpr::cast(node.clone())?.expr()? else {
                return None;
            };
            path.path()?.segment()?.name_ref()?
        };
        let method = match name.text() {
            "unwrap" => Method::Unwrap,
            "expect" => Method::Expect,
            _ => return None,
        };
        Some(Self {
            range: node.text_range(),
            method,
        })
    }
    pub fn question(&self) -> Ask {
        ask(self.range, Want::UnwrapInResult)
    }
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Answer::UnwrapInResult(Some(kind)) =
            facts.answer(self.question().span, Want::UnwrapInResult)?
        else {
            return None;
        };
        let message = match (self.method, kind) {
            (Method::Unwrap, ReturnContainer::Option) => {
                "`unwrap` used in a function that returns an `Option`"
            },
            (Method::Expect, ReturnContainer::Option) => {
                "`expect` used in a function that returns an `Option`"
            },
            (Method::Unwrap, ReturnContainer::Result) => {
                "`unwrap` used in a function that returns a `Result`"
            },
            (Method::Expect, ReturnContainer::Result) => {
                "`expect` used in a function that returns a `Result`"
            },
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

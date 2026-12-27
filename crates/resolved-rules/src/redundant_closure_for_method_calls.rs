use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

use crate::redundant_closure::{argument_range, forwards, ungroup};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::redundant_closure_for_method_calls",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
pub struct MethodForwarding {
    pub range: TextRange,
    closure: TextRange,
}

impl MethodForwarding {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let closure = ast::ClosureExpr::cast(node.clone())?;
        let ast::Expr::MethodCallExpr(method) = ungroup(closure.body()?)? else {
            return None;
        };
        if method.arg_list()?.args().next().is_some()
            || method
                .syntax()
                .descendants()
                .any(|node| ast::MacroCall::can_cast(node.kind()))
        {
            return None;
        }
        let parameters = closure.param_list()?;
        let mut parameters = parameters.params();
        let parameter = parameters.next()?;
        if parameters.next().is_some() {
            return None;
        }
        forwards(&parameter, method.receiver()?)?;
        Some(Self {
            range: argument_range(&closure)?,
            closure: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(self) -> Ask {
        crate::ask(self.closure, Want::MethodForwardingClosure)
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let asked = self.question();
        facts.holds(asked.span, asked.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "redundant closure",
        })
    }
}

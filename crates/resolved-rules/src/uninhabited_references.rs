use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::uninhabited_references",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
enum SiteKind {
    ReturnReference,
    Dereference,
}

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    ask: Ask,
    kind: SiteKind,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::Fn::can_cast(node.kind()) && !ast::PrefixExpr::can_cast(node.kind()) {
            return None;
        }
        if node
            .ancestors()
            .any(|ancestor| ast::MacroCall::can_cast(ancestor.kind()))
        {
            return None;
        }
        if let Some(function) = ast::Fn::cast(node.clone()) {
            let written = function.ret_type()?.ty()?;
            if !matches!(written, ast::Type::RefType(_)) {
                return None;
            }
            let range = written.syntax().text_range();
            return Some(Self {
                range,
                ask: crate::ask(range, Want::EmptyReferent),
                kind: SiteKind::ReturnReference,
            });
        }
        let expression = ast::PrefixExpr::cast(node.clone())?;
        if expression.op_kind()? != ast::UnaryOp::Deref {
            return None;
        }
        let range = expression.syntax().text_range();
        Some(Self {
            range,
            ask: crate::ask(range, Want::EmptyReferent),
            kind: SiteKind::Dereference,
        })
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.ask
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Answer::Holds(true) = facts.answer(self.ask.span, self.ask.want)? else {
            return None;
        };
        let message = match self.kind {
            SiteKind::ReturnReference => {
                "dereferencing a reference to an uninhabited type would be undefined behavior"
            },
            SiteKind::Dereference => {
                "dereferencing a reference to an uninhabited type is undefined behavior"
            },
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

#[cfg(test)]
#[path = "tests/uninhabited_references.rs"]
mod tests;

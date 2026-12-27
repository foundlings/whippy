use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_borrow",
    groups: &["clippy::style", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

/// A written borrow in a supported argument or receiver position.
#[derive(Clone, Copy)]
pub struct Borrow {
    pub range: TextRange,
    asked: TextRange,
}

impl Borrow {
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
        let parent = argument.parent()?;
        let eligible = if let Some(list) = ast::ArgList::cast(parent.clone()) {
            let call = list.syntax().parent()?;
            ast::CallExpr::can_cast(call.kind()) || ast::MethodCallExpr::can_cast(call.kind())
        } else if let Some(call) = ast::MethodCallExpr::cast(parent.clone()) {
            call.receiver()
                .is_some_and(|receiver| receiver.syntax() == &argument)
        } else if let Some(call) = ast::CallExpr::cast(parent.clone()) {
            let mut operand = borrow.expr()?;
            while let ast::Expr::ParenExpr(group) = operand {
                operand = group.expr()?;
            }
            matches!(operand, ast::Expr::FieldExpr(_))
                && call
                    .expr()
                    .is_some_and(|callee| callee.syntax() == &argument)
        } else {
            ast::FieldExpr::can_cast(parent.kind())
        };
        eligible.then(|| Self {
            range: crate::code_range(&argument),
            asked: argument.text_range(),
        })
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

use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_borrow",
    groups: &["clippy::style", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

/// A written borrow in a supported coercion or receiver position.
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
        let eligible = if let Some(tuple) = ast::TupleExpr::cast(parent.clone()) {
            let outer = tuple.syntax().parent()?;
            borrow.mut_token().is_none()
                && (ast::LetStmt::cast(outer.clone())
                    .is_some_and(|binding| matches!(binding.ty(), Some(ast::Type::TupleType(_))))
                    || ast::ArgList::cast(outer)
                        .and_then(|args| args.syntax().parent())
                        .is_some_and(|call| {
                            ast::CallExpr::can_cast(call.kind())
                                || ast::MethodCallExpr::can_cast(call.kind())
                        }))
        } else if let Some(binding) = ast::LetStmt::cast(parent.clone()) {
            matches!(binding.ty(), Some(ast::Type::RefType(_)))
        } else if let Some(arm) = ast::MatchArm::cast(parent.clone()) {
            let list = ast::MatchArmList::cast(arm.syntax().parent()?)?;
            let matched = ast::MatchExpr::cast(list.syntax().parent()?)?;
            let outer = matched.syntax().parent()?;
            ast::ArgList::can_cast(outer.kind())
                || ast::LetStmt::cast(outer).is_some_and(|binding| {
                    matches!(binding.ty(), Some(ast::Type::RefType(_)))
                        || (binding.ty().is_none() && borrow.mut_token().is_none())
                })
        } else if let Some(list) = ast::StmtList::cast(parent.clone()) {
            borrow.mut_token().is_none()
                && list.syntax().parent()?.parent()?.kind() == ra_ap_syntax::SyntaxKind::MATCH_ARM
        } else if let Some(exit) = ast::BreakExpr::cast(parent.clone()) {
            borrow.mut_token().is_none()
                && exit.lifetime().is_none()
                && exit
                    .syntax()
                    .ancestors()
                    .any(|n| ast::MatchArm::can_cast(n.kind()))
        } else if let Some(list) = ast::ArgList::cast(parent.clone()) {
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

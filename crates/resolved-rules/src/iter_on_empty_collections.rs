//! Detect written iterator calls on empty arrays and standard `None` values.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_on_empty_collections",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    message: &'static str,
}

impl Site {
    pub(crate) fn method(call: &ast::MethodCallExpr) -> Option<Self> {
        let name = call.name_ref()?;
        let message = match name.text() {
            "iter" => "`iter` call on an empty collection",
            "iter_mut" => "`iter_mut` call on an empty collection",
            "into_iter" => "`into_iter` call on an empty collection",
            _ => return None,
        };
        match call.receiver()? {
            ast::Expr::ArrayExpr(array) => {
                let ast::ArrayExprKind::ElementList(mut elements) = array.kind() else {
                    return None;
                };
                if elements.next().is_some() {
                    return None;
                }
            },
            ast::Expr::PathExpr(path) if path.path()?.segment()?.name_ref()?.text() == "None" => (),
            _ => return None,
        }
        if call.arg_list()?.args().next().is_some() || constrained(call.syntax()) {
            return None;
        }
        Some(Self {
            range: call.syntax().text_range(),
            message,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::EmptyIterator)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !matches!(
            facts.answer(crate::span(self.range), Want::EmptyIterator)?,
            Answer::Holds(true)
        ) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: self.message,
            },
            crate::SourceEdit {
                range: self.range,
                replacement: "std::iter::empty()".to_owned(),
            },
        ))
    }
}

// Keep the concrete iterator type when the parent expression unifies it
// with another branch or a parameter. Iterator::chain accepts IntoIterator.
pub(crate) fn constrained(node: &SyntaxNode) -> bool {
    for parent in node.ancestors().skip(1) {
        if ast::ParenExpr::can_cast(parent.kind())
            || ast::BlockExpr::can_cast(parent.kind())
            || ast::StmtList::can_cast(parent.kind())
        {
            continue;
        }
        if let Some(binding) = ast::LetStmt::cast(parent.clone()) {
            return binding.ty().is_some();
        }
        if ast::ArgList::can_cast(parent.kind()) {
            return !parent
                .parent()
                .and_then(ast::MethodCallExpr::cast)
                .and_then(|m| m.name_ref())
                .is_some_and(|n| n.text() == "chain");
        }
        return ast::MatchArm::can_cast(parent.kind())
            || ast::IfExpr::can_cast(parent.kind())
            || ast::Fn::can_cast(parent.kind())
            || ast::ClosureExpr::can_cast(parent.kind())
            || ast::ReturnExpr::can_cast(parent.kind())
            || ast::BreakExpr::can_cast(parent.kind());
    }
    true
}

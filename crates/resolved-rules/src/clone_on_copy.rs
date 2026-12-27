use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, HasArgList},
};
use crate::ask;
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::clone_on_copy",
    groups: &["clippy::complexity", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn question(site: Cloning) -> Ask {
    ask(site.range, Want::CopyClone)
}

#[must_use]
pub fn check(site: Cloning, facts: &Facts) -> Option<Candidate> {
    let asked = question(site);
    facts.holds(asked.span, asked.want).then_some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "using `clone` on a type which implements the `Copy` trait",
    })
}

/// A written call that might invoke the standard Clone trait.
#[derive(Clone, Copy)]
pub struct Cloning {
    pub range: TextRange,
}

impl Cloning {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let named_clone = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            call.name_ref()?.text() == "clone" && call.arg_list()?.args().next().is_none()
        } else if let Some(call) = ast::CallExpr::cast(node.clone()) {
            let ast::Expr::PathExpr(callee) = call.expr()? else {
                return None;
            };
            let path = callee.path()?;
            path.qualifier().is_some()
                && path.segment()?.name_ref()?.text() == "clone"
                && call.arg_list()?.args().count() == 1
        } else {
            false
        };
        if !named_clone {
            return None;
        }
        let outer = node
            .ancestors()
            .skip(1)
            .find(|parent| !ast::ParenExpr::can_cast(parent.kind()))?;
        let by_reference = ast::LetStmt::cast(outer.clone())
            .and_then(|statement| statement.pat())
            .is_some_and(|pattern| {
                pattern
                    .syntax()
                    .descendants_with_tokens()
                    .any(|element| element.kind() == SyntaxKind::REF_KW)
            });
        (!by_reference && !ast::RefExpr::can_cast(outer.kind())).then_some(Self {
            range: node.text_range(),
        })
    }
}

#[cfg(test)]
#[path = "tests/clone_on_copy.rs"]
mod tests;

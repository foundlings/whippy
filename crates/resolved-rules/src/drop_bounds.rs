//! Standard Drop bounds on free-function type parameters and where predicates.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardTrait, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "drop_bounds",
    groups: &[],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::TypeBound::can_cast(node.kind()) {
            return None;
        }
        let bound = ast::TypeBound::cast(node.clone())?;
        let list = bound.syntax().parent()?;
        if !ast::TypeBoundList::can_cast(list.kind())
            || !list.parent().is_some_and(|parent| {
                ast::TypeParam::can_cast(parent.kind()) || ast::WherePred::can_cast(parent.kind())
            })
        {
            return None;
        }
        let function = bound.syntax().ancestors().find_map(ast::Fn::cast)?;
        if function
            .syntax()
            .parent()
            .is_some_and(|parent| ast::AssocItemList::can_cast(parent.kind()))
        {
            return None;
        }
        let ast::Type::PathType(path_type) = bound.ty()? else {
            return None;
        };
        if path_type.path()?.segment()?.name_ref()?.text() != "Drop" {
            return None;
        }

        Some(Self {
            range: path_type.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::StandardTrait(StandardTrait::Drop))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(
                self.question().span,
                Want::StandardTrait(StandardTrait::Drop),
            )
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "bounds of the form `T: Drop` are most likely incorrect",
            })
    }
}

#[cfg(test)]
#[path = "tests/drop_bounds.rs"]
mod tests;

use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasTypeBounds};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::trait_duplication_in_bounds",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
}

#[cfg(test)]
#[path = "tests/trait_duplication_in_bounds.rs"]
mod tests;

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let list = ast::TypeBoundList::cast(node.clone())?;
        if list.bounds().count() < 2
            || list
                .syntax()
                .ancestors()
                .any(|ancestor| ast::AssocTypeArg::cast(ancestor).is_some())
            || list.syntax().ancestors().filter_map(ast::Type::cast).any(|ty| {
                matches!(ty, ast::Type::DynTraitType(_) | ast::Type::ImplTraitType(_))
            })
            || list
                .syntax()
                .ancestors()
                .filter_map(ast::WherePred::cast)
                .any(|predicate| {
                    matches!(predicate.ty(), Some(ast::Type::PathType(ref ty)) if ty.path().is_some_and(|path| path.qualifier().is_some()))
                })
        {
            return None;
        }
        Some(Self {
            range: list.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.range, Want::TraitBoundDuplicates)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        let Some(Answer::Spans(duplicates)) = facts.answer(question.span, question.want) else {
            return None;
        };
        (!duplicates.is_empty()).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "these bounds contain repeated elements",
        })
    }
}

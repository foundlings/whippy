use crate::written_types::{Path, Standard, only_argument, owner, shared_reference, signature_or_field};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::borrowed_box",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    boxed: Path,
    object: Option<Ask>,
}

impl Site {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        let ast::Type::RefType(_) = ty else {
            return None;
        };
        let boxed = shared_reference(ty)?;
        let payload = only_argument(&boxed)?;
        let node = ty.syntax();
        let location = owner(node)?;
        (signature_or_field(node)
            || ast::LetStmt::can_cast(location.kind())
            || (ast::Param::can_cast(location.kind())
                && location
                    .parent()
                    .and_then(|list| list.parent())
                    .is_some_and(|parent| ast::ClosureExpr::can_cast(parent.kind()))))
        .then_some(Self {
            range: node.text_range(),
            boxed: Path::lower(&boxed, Standard::Box)?,
            object: matches!(payload, ast::Type::DynTraitType(_))
                .then(|| crate::ask(payload.syntax().text_range(), Want::BorrowedBoxTarget)),
        })
    }

    pub fn questions(&self, renames: &[(String, String)]) -> impl Iterator<Item = Ask> {
        [Some(self.boxed.question()), self.object]
            .into_iter()
            .flatten()
            .filter(move |_| self.boxed.may_match(renames))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (self.boxed.resolves(facts)
            && self
                .object
                .is_none_or(|object| facts.holds(object.span, object.want)))
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "you seem to be trying to use `&Box<T>`",
        })
    }
}

#[cfg(test)]
#[path = "tests/borrowed_box.rs"]
mod tests;

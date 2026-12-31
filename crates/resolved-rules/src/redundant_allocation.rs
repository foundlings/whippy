use crate::written_types::{Path, Standard, only_argument};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::redundant_allocation",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    outer: Path,
    payload: Payload,
}

enum Payload {
    BorrowedReference,
    NestedPointer { inner: Path, sized: Ask },
}

impl Site {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        let outer = Path::lower(ty, Standard::PointerWrapper)?;
        let inner_ty = only_argument(ty)?;
        let payload = if matches!(&inner_ty, ast::Type::RefType(_)) {
            if !crate::written_types::signature_or_field(ty.syntax())
                || crate::written_types::exported(ty.syntax())
            {
                return None;
            }
            Payload::BorrowedReference
        } else {
            let inner_payload = only_argument(&inner_ty)?;
            let sized = crate::ask(inner_payload.syntax().text_range(), Want::WrittenTypeSized);
            if matches!(
                inner_payload,
                ast::Type::DynTraitType(_) | ast::Type::SliceType(_) | ast::Type::ImplTraitType(_)
            ) || inner_payload.syntax().text() == "str"
            {
                return None;
            }
            Payload::NestedPointer {
                inner: Path::lower(&inner_ty, Standard::PointerWrapper)?,
                sized,
            }
        };
        Some(Self {
            range: ty.syntax().text_range(),
            outer,
            payload,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = whippy_evidence::Ask> {
        let outer = self.outer.question();
        match &self.payload {
            Payload::BorrowedReference => [Some(outer), None, None].into_iter().flatten(),
            Payload::NestedPointer { inner, sized } => {
                [Some(outer), Some(inner.question()), Some(*sized)]
                    .into_iter()
                    .flatten()
            },
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.outer.collection(facts)?;
        let message = match &self.payload {
            Payload::BorrowedReference => {
                "a pointer wrapper around a reference adds a redundant allocation"
            },
            Payload::NestedPointer { inner, sized } => {
                if !facts.holds(sized.span, sized.want) {
                    return None;
                }
                inner.collection(facts)?;
                "nested pointers add a redundant allocation"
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
#[path = "tests/redundant_allocation.rs"]
mod tests;

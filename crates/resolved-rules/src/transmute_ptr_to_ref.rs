use whippy_levels::{Level, Lint};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, call_name};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::transmute_ptr_to_ref",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};
pub const MESSAGE: &str = "transmute from a pointer type to a reference type";
#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
    (call_name(&call)?.text() == "transmute")
        .then(|| {
            Site::new(
                node,
                node,
                PointerCheck::PointerReferenceTransmute,
                &LINT,
                MESSAGE,
            )
        })
        .and_then(|site| site.with_minimum(node, (1, 0)))
}
#[path = "tests/transmute_ptr_to_ref.rs"]
#[cfg(test)]
mod tests;

use whippy_evidence::{Answer, Facts, PointerConversion, PointerRegions, ReferenceKind};
use whippy_candidate::Candidate;

pub enum Edit {
    Machine(String),
    Review(String),
}

#[must_use]
pub fn wrapped(
    site: Site,
    facts: &Facts,
    configured: Option<&str>,
    manifest: Option<(u64, u64)>,
) -> Option<(Candidate, String, Edit)> {
    let question = site.question();
    let Answer::WrappedPointer(pointer) = facts.answer(question.span, question.want)? else {
        return None;
    };
    let message = format!(
        "transmute from a pointer type (`{}`) to a reference type (`{}`)",
        pointer.source, pointer.target
    );
    let (borrow, cast) = match pointer.reference {
        ReferenceKind::Shared => ("&*", "*const"),
        ReferenceKind::Mutable => ("&mut *", "*mut"),
    };
    let arg = &pointer.projection;
    let cast_to = |ty: &str| format!("{borrow}({arg} as {cast} {ty})");
    let edit = match &pointer.conversion {
        PointerConversion::Direct => Edit::Machine(format!("{borrow}{arg}")),
        PointerConversion::Cast(ty) => Edit::Machine(cast_to(ty)),
        PointerConversion::WideWithRegions(ty) => Edit::Review(cast_to(ty)),
        PointerConversion::Sized { pointee, regions } => {
            Edit::Machine(if site.supports((1, 38), configured, manifest) {
                format!("{borrow}{arg}.cast::<{pointee}>()")
            } else {
                match regions {
                    PointerRegions::Erased => {
                        format!("{borrow}({arg} as {cast} () as {cast} {pointee})")
                    },
                    PointerRegions::Absent => cast_to(pointee),
                }
            })
        },
    };
    Some((
        Candidate {
            lint: &LINT,
            range: site.range,
            message: MESSAGE,
        },
        message,
        edit,
    ))
}

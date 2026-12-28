use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_borrowed_reference",
    groups: &["clippy::complexity", "clippy::all"],
    default: Level::Warn,
};

fn shared_binding(binding: &ast::IdentPat) -> bool {
    binding.ref_token().is_some() && binding.mut_token().is_none() && binding.pat().is_none()
}

fn all_shared(patterns: impl Iterator<Item = ast::Pat>) -> bool {
    let mut has_shared_binding = false;
    for pattern in patterns {
        match crate::pattern_sites::unparenthesized(pattern) {
            Some(ast::Pat::IdentPat(binding)) if shared_binding(&binding) => {
                has_shared_binding = true
            },
            Some(ast::Pat::WildcardPat(_) | ast::Pat::RestPat(_)) => {},
            _ => return false,
        }
    }
    has_shared_binding
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let reference = ast::RefPat::cast(node.clone())?;
    if reference.mut_token().is_some()
        || node
            .ancestors()
            .skip(1)
            .take_while(|parent| {
                ast::Pat::can_cast(parent.kind())
                    || ast::RecordPatFieldList::can_cast(parent.kind())
                    || ast::RecordPatField::can_cast(parent.kind())
            })
            .any(|parent| ast::OrPat::can_cast(parent.kind()))
    {
        return None;
    }
    let message = match crate::pattern_sites::unparenthesized(reference.pat()?)? {
        ast::Pat::IdentPat(binding) if shared_binding(&binding) => {
            "this pattern takes a reference on something that is being dereferenced"
        },
        ast::Pat::SlicePat(slice) if all_shared(slice.pats()) => {
            "dereferencing a slice pattern where every element takes a reference"
        },
        ast::Pat::TuplePat(tuple) if all_shared(tuple.fields()) => {
            "dereferencing a tuple pattern where every element takes a reference"
        },
        ast::Pat::TupleStructPat(tuple) if all_shared(tuple.fields()) => {
            "dereferencing a tuple pattern where every element takes a reference"
        },
        ast::Pat::RecordPat(record) => {
            let fields = record
                .record_pat_field_list()?
                .fields()
                .map(|field| field.pat())
                .collect::<Option<Vec<_>>>()?;
            if !all_shared(fields.into_iter()) {
                return None;
            }
            "dereferencing a struct pattern where every field's pattern takes a reference"
        },
        _ => return None,
    };
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message,
    })
}

#[cfg(test)]
#[path = "tests/needless_borrowed_reference.rs"]
mod tests;

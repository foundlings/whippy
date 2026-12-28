use crate::msrv::{self, Msrv};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_static_lifetimes",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

fn references(ty: ast::Type, message: &'static str, candidates: &mut Vec<Candidate>) {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only elided references and their structural containers qualify"
    )]
    match ty {
        ast::Type::RefType(reference) => {
            let Some(inner) = reference.ty() else {
                return;
            };
            if matches!(
                &inner,
                ast::Type::PathType(_)
                    | ast::Type::SliceType(_)
                    | ast::Type::ArrayType(_)
                    | ast::Type::TupleType(_)
            ) && let Some(lifetime) = reference.lifetime()
                && let Some(token) = lifetime.lifetime_ident_token()
                && token.text() == "'static"
            {
                candidates.push(Candidate {
                    lint: &LINT,
                    range: token.text_range(),
                    message,
                });
            }
            references(inner, message, candidates);
        },
        ast::Type::TupleType(tuple) => {
            for inner in tuple.fields() {
                references(inner, message, candidates);
            }
        },
        ast::Type::ArrayType(array) => {
            if let Some(inner) = array.ty() {
                references(inner, message, candidates);
            }
        },
        ast::Type::SliceType(slice) => {
            if let Some(inner) = slice.ty() {
                references(inner, message, candidates);
            }
        },
        _ => {},
    }
}

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    let (ty, message) = if let Some(constant) = crate::syntax_cast::<ast::Const>(node) {
        (
            constant.ty(),
            "constants have by default a `'static` lifetime",
        )
    } else if let Some(static_item) = crate::syntax_cast::<ast::Static>(node) {
        (
            static_item.ty(),
            "statics have by default a `'static` lifetime",
        )
    } else {
        return;
    };
    if node.parent().is_some_and(|owner| {
        ast::AssocItemList::can_cast(owner.kind()) || ast::ExternItemList::can_cast(owner.kind())
    }) || !matches!(
        msrv::inherited(node),
        Some(Msrv::Unspecified | Msrv::Explicit(1, 17..) | Msrv::Explicit(2.., _))
    ) {
        return;
    }
    if let Some(ty) = ty {
        references(ty, message, candidates);
    }
}

#[cfg(test)]
#[path = "tests/redundant_static_lifetimes.rs"]
mod tests;

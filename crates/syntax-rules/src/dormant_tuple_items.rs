//! Written crate-local tuple structs and private inherent methods for semantic liveness checks.
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasAttrs, HasGenericParams, HasName, HasVisibility},
};
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_candidate::Candidate;

pub use crate::dead_code::LINT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    TupleStruct,
    InherentMethod,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site {
    range: TextRange,
    kind: Kind,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sites(Vec<Site>);

#[derive(Default)]
pub struct WrittenItems {
    structures: Vec<ast::Struct>,
    implementations: Vec<ast::Impl>,
}

impl WrittenItems {
    pub fn observe(&mut self, node: &ra_ap_syntax::SyntaxNode) {
        if let Some(structure) = ast::Struct::cast(node.clone()) {
            if structure
                .name()
                .is_some_and(|name| !name.text().starts_with('_'))
                && structure
                    .attrs()
                    .all(|attr| matches!(attr.simple_name().as_deref(), Some("doc" | "derive")))
                && structure.generic_param_list().is_none()
                && structure.where_clause().is_none()
                && structure.visibility().is_none_or(|visibility| {
                    matches!(
                        visibility.kind(),
                        ast::VisibilityKind::Pub | ast::VisibilityKind::PubCrate
                    )
                })
                && matches!(
                    structure.field_list(),
                    Some(ast::FieldList::TupleFieldList(ref fields))
                        if fields.fields().next().is_some()
                )
            {
                self.structures.push(structure);
            }
        } else if let Some(implementation) = ast::Impl::cast(node.clone())
            && implementation.trait_().is_none()
            && implementation.attrs().next().is_none()
            && implementation.generic_param_list().is_none()
            && implementation.where_clause().is_none()
        {
            self.implementations.push(implementation);
        }
    }

    #[must_use]
    pub fn finish(self) -> Sites {
        let mut counts = std::collections::HashMap::<String, usize>::new();
        let mut sites = Vec::new();
        for name in self.structures.iter().filter_map(ast::Struct::name) {
            *counts.entry(name.text().to_owned()).or_default() += 1;
            sites.push(Site {
                range: name.syntax().text_range(),
                kind: Kind::TupleStruct,
            });
        }
        for implementation in self.implementations {
            let Some(ast::Type::PathType(self_type)) = implementation.self_ty() else {
                continue;
            };
            let Some(self_name) = self_type.path().and_then(|path| path.as_single_name_ref())
            else {
                continue;
            };
            if counts.get(self_name.text()) != Some(&1) {
                continue;
            }
            let Some(items) = implementation.assoc_item_list() else {
                continue;
            };
            sites.extend(items.assoc_items().filter_map(|item| {
                let ast::AssocItem::Fn(function) = item else {
                    return None;
                };
                if function.visibility().is_some()
                    || !function
                        .attrs()
                        .all(|attr| matches!(attr.simple_name().as_deref(), Some("doc" | "inline")))
                    || function.generic_param_list().is_some()
                    || function.where_clause().is_some()
                {
                    return None;
                }
                let name = function.name()?;
                if name.text().starts_with('_') {
                    return None;
                }
                Some(Site {
                    range: name.syntax().text_range(),
                    kind: Kind::InherentMethod,
                })
            }));
        }
        sites.sort_unstable_by_key(|site| (site.range.start(), site.range.end()));
        sites.dedup();
        Sites(sites)
    }
}

impl Sites {
    #[must_use]
    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        self.0.iter().map(|site| Ask {
            span: Span {
                start: site.range.start().into(),
                end: site.range.end().into(),
            },
            want: Want::DormantTupleItem,
        })
    }

    #[must_use]
    pub fn candidates<'a>(&'a self, facts: &'a Facts) -> impl Iterator<Item = Candidate> + 'a {
        self.0.iter().filter_map(move |site| {
            let span = Span {
                start: site.range.start().into(),
                end: site.range.end().into(),
            };
            matches!(
                facts.answer(span, Want::DormantTupleItem),
                Some(Answer::Holds(true))
            )
            .then_some(Candidate {
                lint: &LINT,
                range: site.range,
                message: match site.kind {
                    Kind::TupleStruct => "tuple struct is never constructed",
                    Kind::InherentMethod => "inherent method is never used",
                },
            })
        })
    }
}

#[cfg(test)]
#[path = "tests/dormant_tuple_items.rs"]
mod tests;

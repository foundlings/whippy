use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::{HasGenericParams, HasName, HasTypeBounds}};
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
    origin: Origin,
    counterpart: Option<TextRange>,
}

#[derive(Clone, Copy)]
enum Origin {
    BoundList,
    WhereClause,
    TraitDeclaration,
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
            origin: Origin::BoundList,
            counterpart: None,
        })
    }

    /// Finds simple bounds written both inline and in a where clause, or on a
    /// trait and its method's `Self` predicate.
    #[must_use]
    pub fn cross_list(node: &SyntaxNode) -> Vec<Self> {
        let Some(function) = ast::Fn::cast(node.clone()) else {
            return Vec::new();
        };
        let Some(where_clause) = function.where_clause() else {
            return Vec::new();
        };
        let where_bounds = where_clause
            .predicates()
            .filter_map(|predicate| {
                let subject = predicate.ty()?.syntax().text().to_string();
                let bounds = predicate.type_bound_list()?;
                Some((subject, bounds.bounds().collect::<Vec<_>>()))
            })
            .collect::<Vec<_>>();
        let mut sites = Vec::new();

        if let Some(parameters) = function.generic_param_list() {
            for parameter in parameters.generic_params() {
                let ast::GenericParam::TypeParam(parameter) = parameter else {
                    continue;
                };
                let Some(name) = parameter.name() else {
                    continue;
                };
                let Some(inline) = parameter.type_bound_list() else {
                    continue;
                };
                let subject = name.syntax().text().to_string();
                append_matches(
                    &mut sites,
                    inline.bounds().collect::<Vec<_>>(),
                    where_bounds
                        .iter()
                        .filter(|(where_subject, _)| *where_subject == subject)
                        .flat_map(|(_, bounds)| bounds.iter().cloned())
                        .collect(),
                    Origin::WhereClause,
                );
            }
        }

        if let Some(trait_item) = function
            .syntax()
            .ancestors()
            .find_map(ast::Trait::cast)
            && let Some(supertraits) = trait_item.type_bound_list()
        {
            append_matches(
                &mut sites,
                supertraits.bounds().collect::<Vec<_>>(),
                where_bounds
                    .iter()
                    .filter(|(subject, _)| subject == "Self")
                    .flat_map(|(_, bounds)| bounds.iter().cloned())
                    .collect(),
                Origin::TraitDeclaration,
            );
        }
        sites
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        match self.counterpart {
            Some(counterpart) => ask(self.range, Want::RepeatedTraitBound(crate::span(counterpart))),
            None => ask(self.range, Want::TraitBoundDuplicates),
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        match (self.counterpart, facts.answer(question.span, question.want)) {
            (Some(_), Some(Answer::Holds(true))) => Some(Candidate {
                lint: &LINT,
                range: self.range,
                message: match self.origin {
                    Origin::WhereClause => "this trait bound is already specified in the where clause",
                    Origin::TraitDeclaration => "this trait bound is already specified in trait declaration",
                    Origin::BoundList => "this trait bound is already specified",
                },
            }),
            (None, Some(Answer::Spans(duplicates))) if !duplicates.is_empty() => Some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "these bounds contain repeated elements",
            }),
            _ => None,
        }
    }
}

fn append_matches(
    sites: &mut Vec<Site>,
    primary: Vec<ast::TypeBound>,
    counterparts: Vec<ast::TypeBound>,
    origin: Origin,
) {
    for bound in primary {
        let Some(key) = simple_bound_key(&bound) else {
            continue;
        };
        for counterpart in &counterparts {
            if simple_bound_key(counterpart).as_deref() == Some(key.as_str()) {
                sites.push(Site {
                    range: bound.syntax().text_range(),
                    origin,
                    counterpart: Some(counterpart.syntax().text_range()),
                });
            }
        }
    }
}

fn simple_bound_key(bound: &ast::TypeBound) -> Option<String> {
    let ast::Type::PathType(path_type) = bound.ty()? else {
        return None;
    };
    let path = path_type.path()?;
    if path.qualifier().is_some() {
        return None;
    }
    let text = path.syntax().text().to_string();
    let normalized = text.chars().filter(|character| !character.is_whitespace()).collect::<String>();
    let (name, binding) = match normalized.split_once('<') {
        Some((name, rest)) => (name, Some(rest.strip_suffix('>')?)),
        None => (normalized.as_str(), None),
    };
    if !simple_identifier(name) {
        return None;
    }
    if let Some(binding) = binding {
        let (item, value) = binding.split_once('=')?;
        if item != "Item" || !simple_identifier(value) {
            return None;
        }
    }
    Some(normalized)
}

fn simple_identifier(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        && value.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
}

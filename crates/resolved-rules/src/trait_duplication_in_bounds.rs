use crate::ask;
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasGenericParams, HasGenericArgs, HasName, HasTypeBounds},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::trait_duplication_in_bounds",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Clone)]
pub struct Site {
    pub range: TextRange,
    origin: Origin,
}

#[derive(Clone)]
enum Origin {
    BoundList,
    Pair {
        kind: PairKind,
        first: TextRange,
        second: TextRange,
        replacement: String,
    },
    Object(Vec<(whippy_evidence::Span, String)>),
    WhereClause(TextRange),
    TraitDeclaration(TextRange),
}

#[derive(Clone, Copy)]
enum PairKind {
    WhereEquality,
    ConstParameter,
}

#[cfg(test)]
#[path = "tests/trait_duplication_in_bounds.rs"]
mod tests;

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let list = ast::TypeBoundList::cast(node.clone())?;
        if let Some(object) = list.syntax().parent().and_then(ast::DynTraitType::cast) {
            let mut parent = object.syntax().parent()?;
            while ast::ParenType::can_cast(parent.kind()) {
                parent = parent.parent()?;
            }
            ast::RefType::cast(parent)?;
            if list.bounds().count() < 3 {
                return None;
            }
            let mut traits = Vec::new();
            for bound in list.bounds() {
                let ast::Type::PathType(path) = bound.ty()? else {
                    return None;
                };
                if bound.syntax().text_range() != path.syntax().text_range()
                    || path
                        .syntax()
                        .descendants()
                        .filter_map(ast::PathSegment::cast)
                        .any(|segment| {
                            segment.generic_arg_list().is_some()
                                || segment.parenthesized_arg_list().is_some()
                        })
                {
                    return None;
                }
                traits.push((
                    crate::span(bound.syntax().text_range()),
                    bound.syntax().text().to_string(),
                ));
            }
            return Some(Self {
                range: list.syntax().text_range(),
                origin: Origin::Object(traits),
            });
        }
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
            origin: duplicate_pair(&list).unwrap_or(Origin::BoundList),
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
            .parent()
            .and_then(|list| list.parent())
            .and_then(ast::Trait::cast)
            && let Some(supertraits) = trait_item.type_bound_list()
        {
            append_matches(
                &mut sites,
                where_bounds
                    .iter()
                    .filter(|(subject, _)| subject == "Self")
                    .flat_map(|(_, bounds)| bounds.iter().cloned())
                    .collect(),
                supertraits.bounds().collect(),
                Origin::TraitDeclaration,
            );
        }
        sites
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        match self.origin {
            Origin::Pair { first, second, .. } => {
                ask(first, Want::RepeatedTraitBound(crate::span(second)))
            },
            Origin::WhereClause(other) | Origin::TraitDeclaration(other) => {
                ask(self.range, Want::RepeatedTraitBound(crate::span(other)))
            },
            Origin::BoundList | Origin::Object(_) => ask(self.range, Want::TraitBoundDuplicates),
        }
    }

    #[must_use]
    pub fn pair_finding(&self, facts: &Facts) -> Option<(Candidate, &str)> {
        let Origin::Pair {
            kind, replacement, ..
        } = &self.origin
        else {
            return None;
        };
        let question = self.question();
        if !matches!(
            facts.answer(question.span, question.want),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: match kind {
                    PairKind::WhereEquality => "these where clauses contain repeated elements",
                    PairKind::ConstParameter => "these bounds contain repeated elements",
                },
            },
            replacement,
        ))
    }

    #[must_use]
    pub fn object_finding(&self, facts: &Facts) -> Option<(Candidate, String)> {
        let edit = self.object_edit(facts)?;
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "this trait bound is already specified in trait declaration",
            },
            edit,
        ))
    }

    fn object_edit(&self, facts: &Facts) -> Option<String> {
        let Origin::Object(bounds) = &self.origin else {
            return None;
        };
        let question = self.question();
        let Answer::Spans(duplicates) = facts.answer(question.span, question.want)? else {
            return None;
        };
        let retained: Vec<_> = bounds
            .iter()
            .filter(|(span, _)| !duplicates.contains(span))
            .map(|(_, text)| text.as_str())
            .collect();
        (!retained.is_empty() && retained.len() < bounds.len()).then(|| retained.join(" + "))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        let message = match (&self.origin, facts.answer(question.span, question.want)?) {
            (Origin::WhereClause(_), Answer::Holds(true)) => {
                "this trait bound is already specified in the where clause"
            },
            (Origin::TraitDeclaration(_), Answer::Holds(true)) => {
                "this trait bound is already specified in trait declaration"
            },
            (Origin::BoundList, Answer::Spans(duplicates)) if !duplicates.is_empty() => {
                "these bounds contain repeated elements"
            },
            _ => return None,
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

fn append_matches(
    sites: &mut Vec<Site>,
    primary: Vec<ast::TypeBound>,
    counterparts: Vec<ast::TypeBound>,
    origin: fn(TextRange) -> Origin,
) {
    for bound in primary {
        let Some(key) = simple_bound_key(&bound) else {
            continue;
        };
        if let Some(other) = counterparts
            .iter()
            .find(|other| simple_bound_key(other).as_ref() == Some(&key))
        {
            sites.push(Site {
                range: bound.syntax().text_range(),
                origin: origin(other.syntax().text_range()),
            });
        }
    }
}

fn simple_bound_key(bound: &ast::TypeBound) -> Option<(String, Option<String>)> {
    if bound.for_binder().is_some()
        || bound.question_mark_token().is_some()
        || bound.const_token().is_some()
        || bound.tilde_token().is_some()
        || bound.async_token().is_some()
    {
        return None;
    }
    let ast::Type::PathType(ty) = bound.ty()? else {
        return None;
    };
    let path = ty.path()?;
    let segment = path.segment()?;
    if path.qualifier().is_some() || segment.parenthesized_arg_list().is_some() {
        return None;
    }
    let name = segment.name_ref()?.text().to_string();
    let Some(list) = segment.generic_arg_list() else {
        return Some((name, None));
    };
    let mut args = list.generic_args();
    let ast::GenericArg::AssocTypeArg(binding) = args.next()? else {
        return None;
    };
    if args.next().is_some() || binding.eq_token().is_none() || binding.name_ref()?.text() != "Item"
    {
        return None;
    }
    let ast::Type::PathType(value) = binding.ty()? else {
        return None;
    };
    Some((
        name,
        Some(value.path()?.as_single_name_ref()?.text().to_string()),
    ))
}

fn duplicate_pair(list: &ast::TypeBoundList) -> Option<Origin> {
    let mut bounds = list.bounds();
    let first = bounds.next()?;
    let second = bounds.next()?;
    if bounds.next().is_some()
        || list
            .syntax()
            .descendants_with_tokens()
            .any(|element| element.kind() == ra_ap_syntax::SyntaxKind::COMMENT)
    {
        return None;
    }
    let parent = list.syntax().parent()?;
    let kind = if ast::TypeParam::can_cast(parent.kind()) {
        for bound in [&first, &second] {
            bound.l_brack_token()?;
            bound.const_token()?;
            bound.r_brack_token()?;
            let ast::Type::PathType(ty) = bound.ty()? else {
                return None;
            };
            let name = ty.path()?.as_single_name_ref()?;
            if name.syntax().text_range() != ty.syntax().text_range()
                || bound.for_binder().is_some()
                || bound.question_mark_token().is_some()
                || bound.async_token().is_some()
                || bound.tilde_token().is_some()
            {
                return None;
            }
        }
        PairKind::ConstParameter
    } else {
        let predicate = ast::WherePred::cast(parent)?;
        let ast::Type::PathType(subject) = predicate.ty()? else {
            return None;
        };
        if subject.path()?.as_single_name_ref()?.syntax().text_range()
            != subject.syntax().text_range()
            || equality(&first)? != equality(&second)?
        {
            return None;
        }
        PairKind::WhereEquality
    };
    Some(Origin::Pair {
        kind,
        first: first.syntax().text_range(),
        second: second.syntax().text_range(),
        replacement: first.syntax().text().to_string(),
    })
}

#[derive(PartialEq)]
enum Equality {
    Projection(String, String),
    Constant(String, String),
}

fn equality(bound: &ast::TypeBound) -> Option<Equality> {
    let ast::Type::PathType(ty) = bound.ty()? else {
        return None;
    };
    if ty.syntax().text_range() != bound.syntax().text_range() {
        return None;
    }
    let path = ty.path()?;
    if path.qualifier().is_some() {
        return None;
    }
    let mut args = path.segment()?.generic_arg_list()?.generic_args();
    let ast::GenericArg::AssocTypeArg(binding) = args.next()? else {
        return None;
    };
    if args.next().is_some()
        || binding.eq_token().is_none()
        || binding
            .syntax()
            .descendants()
            .any(|n| ast::GenericArgList::can_cast(n.kind()))
    {
        return None;
    }
    let name = binding.name_ref()?;
    if let Some(arg) = binding.const_arg() {
        let ast::Expr::Literal(value) = arg.expr()? else {
            return None;
        };
        let digits = value.syntax().text().to_string();
        return digits
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| Equality::Constant(name.text().to_string(), digits));
    }
    if name.text() != "Item" {
        return None;
    }
    let ast::Type::PathType(value) = binding.ty()? else {
        return None;
    };
    let projection = value.path()?;
    let base = projection.qualifier()?.as_single_name_ref()?;
    let associated = projection.segment()?.name_ref()?;
    Some(Equality::Projection(
        base.text().to_string(),
        associated.text().to_string(),
    ))
}

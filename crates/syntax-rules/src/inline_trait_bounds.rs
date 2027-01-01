//! Function and method bounds belong in a `where` clause.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasGenericParams, HasTypeBounds},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::inline_trait_bounds",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Edit {
    pub range: TextRange,
    pub replacement: String,
}

struct Bound {
    removal: TextRange,
    predicate: String,
}

fn bounds(parameter: ast::GenericParam) -> Option<Bound> {
    let (name, colon, list) = match parameter {
        ast::GenericParam::TypeParam(parameter) => (
            parameter.name()?.ident_token()?,
            parameter.colon_token()?,
            parameter.type_bound_list()?,
        ),
        ast::GenericParam::LifetimeParam(parameter) => (
            parameter.lifetime()?.lifetime_ident_token()?,
            parameter.colon_token()?,
            parameter.type_bound_list()?,
        ),
        ast::GenericParam::ConstParam(_) => return None,
    };
    let first = list.bounds().next()?;
    let last = list.bounds().last()?;
    let removed = TextRange::new(colon.text_range().start(), last.syntax().text_range().end());
    let bounds_text = list
        .syntax()
        .text()
        .slice(ra_ap_syntax::TextRange::new(
            first.syntax().text_range().start() - list.syntax().text_range().start(),
            last.syntax().text_range().end() - list.syntax().text_range().start(),
        ))
        .to_string();
    Some(Bound {
        removal: removed,
        predicate: format!("{}: {bounds_text}", name.text()),
    })
}

fn automatically_derived(function: &ast::Fn) -> bool {
    function.syntax().ancestors().any(|ancestor| {
        ancestor
            .children()
            .filter_map(ast::Attr::cast)
            .any(|attribute| attribute.simple_name().as_deref() == Some("automatically_derived"))
    })
}

fn lower(function: &ast::Fn) -> Option<(TextRange, Vec<Edit>)> {
    if automatically_derived(function)
        || function
            .syntax()
            .ancestors()
            .any(|ancestor| ast::ExternItemList::can_cast(ancestor.kind()))
    {
        return None;
    }
    let generics = function.generic_param_list()?;
    let mut collected = Vec::new();
    for parameter in generics.generic_params() {
        if let Some(bound) = bounds(parameter) {
            collected.push(bound);
        }
    }
    if collected.is_empty() {
        return None;
    }
    let predicates = collected
        .iter()
        .map(|bound| bound.predicate.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let mut edits: Vec<_> = collected
        .into_iter()
        .map(|bound| Edit {
            range: bound.removal,
            replacement: String::new(),
        })
        .collect();
    if let Some(clause) = function.where_clause() {
        if let Some(last) = clause.predicates().last() {
            edits.push(Edit {
                range: TextRange::empty(last.syntax().text_range().end()),
                replacement: format!(", {predicates}"),
            });
        } else if let Some(where_token) = clause.where_token() {
            edits.push(Edit {
                range: TextRange::empty(where_token.text_range().end()),
                replacement: format!(" {predicates}"),
            });
        }
    } else {
        let insertion = function
            .ret_type()
            .and_then(|return_type| return_type.ty())
            .map_or_else(
                || {
                    function
                        .param_list()
                        .map(|list| list.syntax().text_range().end())
                },
                |ty| Some(ty.syntax().text_range().end()),
            )?;
        edits.push(Edit {
            range: TextRange::empty(insertion),
            replacement: format!(" where {predicates}"),
        });
    }
    Some((generics.syntax().text_range(), edits))
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let function = ast::Fn::cast(node.clone())?;
    let (range, _) = lower(&function)?;
    Some(Candidate {
        lint: &LINT,
        range,
        message: "inline trait bounds used",
    })
}

#[must_use]
pub fn machine_edits(node: &SyntaxNode) -> Option<Vec<Edit>> {
    let function = ast::Fn::cast(node.clone())?;
    lower(&function).map(|(_, edits)| edits)
}

#[cfg(test)]
#[path = "tests/inline_trait_bounds.rs"]
mod tests;

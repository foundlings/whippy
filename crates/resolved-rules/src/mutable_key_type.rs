use ra_ap_syntax::ast::HasGenericArgs;
use crate::written_types::{Path, Standard};
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::mutable_key_type",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    collection: Path,
    mutable_paths: Vec<Path>,
    key_fields: Vec<TextRange>,
}

impl Site {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        if ty.syntax().ancestors().any(|ancestor| {
            ast::PathExpr::cast(ancestor).is_some_and(|expression| {
                expression
                    .path()
                    .and_then(|path| path.qualifier())
                    .and_then(|path| path.segment())
                    .is_some_and(|segment| segment.generic_arg_list().is_some())
            })
        }) {
            return None;
        }
        let collection = Path::lower(ty, Standard::KeyCollection)?;
        let ast::Type::PathType(path) = ty else {
            return None;
        };
        let first = path
            .path()?
            .segment()?
            .generic_arg_list()?
            .generic_args()
            .next()?;
        let ast::GenericArg::TypeArg(key) = first else {
            return None;
        };
        let wrappers = ty
            .syntax()
            .ancestors()
            .filter_map(ast::Type::cast)
            .filter(|ancestor| ancestor.syntax().text_range() != ty.syntax().text_range())
            .collect::<Vec<_>>();
        if wrappers
            .iter()
            .any(|ancestor| !matches!(ancestor, ast::Type::RefType(_) | ast::Type::ParenType(_)))
        {
            return None;
        }
        let range = ty
            .syntax()
            .ancestors()
            .find_map(ast::LetStmt::cast)
            .map_or_else(
                || {
                    wrappers.last().map_or(ty.syntax().text_range(), |outer| {
                        outer.syntax().text_range()
                    })
                },
                |local| local.syntax().text_range(),
            );
        Self::with_key(collection, &key.ty()?, range)
    }

    #[must_use]
    pub fn lower_expression(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let expression = ast::PathExpr::cast(node.clone())?;
        let path = expression.path()?;
        let written_collection = path.qualifier()?;
        let collection = Path::lower_path(&written_collection, Standard::KeyCollection)?;
        let key = written_collection
            .segment()?
            .generic_arg_list()?
            .generic_args()
            .next()?;
        let ast::GenericArg::TypeArg(key) = key else {
            return None;
        };
        let local = node.ancestors().find_map(ast::LetStmt::cast)?;
        if local.ty().is_some() || !matches!(local.pat()?, ast::Pat::IdentPat(_)) {
            return None;
        }
        let range = local.syntax().text_range();
        Self::with_key(collection, &key.ty()?, range)
    }

    fn with_key(collection: Path, key_ty: &ast::Type, range: TextRange) -> Option<Self> {
        if key_ty
            .syntax()
            .descendants()
            .any(|node| ast::PtrType::can_cast(node.kind()))
        {
            return None;
        }
        let key_types = direct_key_types(key_ty);
        let mutable_paths = key_ty
            .syntax()
            .descendants()
            .filter_map(ast::Type::cast)
            .filter_map(|nested| Path::lower(&nested, Standard::InteriorMutable))
            .collect::<Vec<_>>();
        let key_fields = key_types
            .iter()
            .filter(|ty| named_without_arguments(ty))
            .map(|ty| ty.syntax().text_range())
            .collect();
        Some(Self {
            range,
            collection,
            mutable_paths,
            key_fields,
        })
    }

    pub fn questions<'a>(
        &'a self,
        renames: &'a [(String, String)],
    ) -> impl Iterator<Item = Ask> + 'a {
        let keys = self
            .mutable_paths
            .iter()
            .filter(|key| key.may_match(renames));
        let possible = self.collection.may_match(renames);
        let direct = possible
            .then(|| std::iter::once(self.collection.question()).chain(keys.map(Path::question)))
            .into_iter()
            .flatten();
        let fields = possible
            .then_some(self.key_fields.iter().copied())
            .into_iter()
            .flatten()
            .map(|range| Ask {
                span: Span {
                    start: range.start().into(),
                    end: range.end().into(),
                },
                want: Want::MutableKeyFields,
            });
        direct.chain(fields)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let direct_mutability = self.mutable_paths.iter().any(|path| path.resolves(facts));
        let field_mutability = self.key_fields.iter().any(|range| {
            matches!(
                facts.answer(span(*range), Want::MutableKeyFields),
                Some(Answer::Holds(true))
            )
        });
        (self.collection.resolves(facts) && (direct_mutability || field_mutability)).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "mutable key type",
            },
        )
    }
}

fn direct_key_types(key: &ast::Type) -> Vec<ast::Type> {
    let peeled = peel(key.clone());
    match peeled {
        ast::Type::TupleType(tuple) => tuple.fields().map(peel).collect(),
        other => vec![other],
    }
}

fn peel(mut ty: ast::Type) -> ast::Type {
    loop {
        match ty {
            ast::Type::ParenType(paren) => {
                let Some(inner) = paren.ty() else {
                    return ast::Type::ParenType(paren);
                };
                ty = inner;
            },
            ast::Type::RefType(reference) => {
                let Some(inner) = reference.ty() else {
                    return ast::Type::RefType(reference);
                };
                ty = inner;
            },
            _ => return ty,
        }
    }
}

fn named_without_arguments(ty: &ast::Type) -> bool {
    let ast::Type::PathType(path) = peel(ty.clone()) else {
        return false;
    };
    path.path()
        .and_then(|path| path.segment())
        .is_some_and(|segment| segment.generic_arg_list().is_none())
}

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

#[cfg(test)]
#[path = "tests/mutable_key_type.rs"]
mod tests;

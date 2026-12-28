use ra_ap_syntax::ast::HasArgList;
use crate::{ask, code_range, container_type};
use ra_ap_syntax::{
    AstNode, SyntaxKind, TextRange, ast,
    ast::{HasLoopBody, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::for_kv_map",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

enum Projection {
    Keys,
    Values,
}

pub struct Site {
    projection: Projection,
    pub range: TextRange,
    map: TextRange,
    borrowed_iterable: bool,
}

impl Site {
    #[must_use]
    pub fn lower(loop_: &ast::ForExpr) -> Option<Self> {
        let ast::Pat::TuplePat(tuple) = loop_.pat()? else {
            return None;
        };
        let fields = tuple.fields().collect::<Vec<_>>();
        let [key, value] = fields.as_slice() else {
            return None;
        };
        let body = loop_.loop_body()?;
        let projection = if unused_binding(key, &body) {
            Projection::Values
        } else if unused_binding(value, &body) {
            Projection::Keys
        } else {
            return None;
        };
        let iterable = loop_.iterable()?;
        let (map, borrowed_iterable) = if let ast::Expr::MethodCallExpr(method) = &iterable
            && matches!(method.name_ref()?.text(), "iter" | "iter_mut")
            && method.arg_list()?.args().next().is_none()
        {
            (method.receiver()?.syntax().text_range(), true)
        } else {
            (iterable.syntax().text_range(), false)
        };
        Some(Self {
            projection,
            range: code_range(iterable.syntax()),
            map,
            borrowed_iterable,
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.map, Want::Type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let answer = facts.answer(self.ask().span, Want::Type);
        let borrowed = self.borrowed_iterable
            || matches!(
                answer,
                Some(whippy_evidence::Answer::Type(
                    whippy_evidence::Type::Reference(_)
                ))
            );
        (borrowed && container_type::is_map(answer)).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: match self.projection {
                Projection::Keys => "you seem to want to iterate on a map's keys",
                Projection::Values => "you seem to want to iterate on a map's values",
            },
        })
    }
}

fn unused_binding(pattern: &ast::Pat, body: &ast::BlockExpr) -> bool {
    if matches!(pattern, ast::Pat::WildcardPat(_)) {
        return true;
    }
    let ast::Pat::IdentPat(binding) = pattern else {
        return false;
    };
    let Some(name) = binding.name() else {
        return false;
    };
    let ident = name.text().trim_start_matches("r#");
    if !ident.starts_with('_') || binding.at_token().is_some() {
        return false;
    }

    // A macro input may use a name without creating an AST NameRef. Treat
    // potential format captures and shadowing conservatively as uses.
    !body
        .syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::SyntaxElement::into_token)
        .any(|token| {
            if token.kind() == SyntaxKind::IDENT {
                return token.text().trim_start_matches("r#") == ident;
            }
            token.kind() == SyntaxKind::STRING
                && token.text().match_indices(ident).any(|(start, _)| {
                    let Some((before, rest)) = token.text().split_at_checked(start) else {
                        return false;
                    };
                    let Some(after) = rest.strip_prefix(ident) else {
                        return false;
                    };
                    after.starts_with('$')
                        || (before.ends_with('{') && after.starts_with(['}', ':']))
                })
        })
}

#[cfg(test)]
#[path = "tests/for_kv_map.rs"]
mod tests;

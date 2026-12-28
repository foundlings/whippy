use ra_ap_syntax::ast::HasArgList;
use crate::{ask, code_range, container_type};
use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasLoopBody, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::for_kv_map",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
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
        let key_unused = unused_binding(key, &body);
        let value_unused = unused_binding(value, &body);
        if key_unused == value_unused {
            return None;
        }
        let iterable = loop_.iterable()?;
        let (map, borrowed_iterable) = match &iterable {
            ast::Expr::MethodCallExpr(method)
                if matches!(method.name_ref()?.text(), "iter" | "iter_mut")
                    && method.arg_list()?.args().next().is_none() =>
            {
                (method.receiver()?.syntax().text_range(), true)
            },
            _ => (iterable.syntax().text_range(), false),
        };
        Some(Self {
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
            message: "you seem to want to iterate on a map's values",
        })
    }
}

fn unused_binding(pattern: &ast::Pat, body: &ast::BlockExpr) -> bool {
    match pattern {
        ast::Pat::WildcardPat(_) => true,
        ast::Pat::IdentPat(binding) => binding.name().is_some_and(|name| {
            !body
                .syntax()
                .descendants()
                .filter_map(ast::NameRef::cast)
                .any(|reference| reference.text() == name.text())
        }),
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/for_kv_map.rs"]
mod tests;

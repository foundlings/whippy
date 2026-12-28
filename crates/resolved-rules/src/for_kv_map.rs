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
    iterable: TextRange,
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
        Some(Self {
            range: code_range(iterable.syntax()),
            iterable: iterable.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.iterable, Want::Type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        container_type::is_map(facts.answer(self.ask().span, Want::Type)).then_some(Candidate {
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

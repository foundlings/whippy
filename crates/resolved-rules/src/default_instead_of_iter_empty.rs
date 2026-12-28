use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Origin, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::default_instead_of_iter_empty",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    core: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        if call.arg_list()?.args().next().is_some() {
            return None;
        }
        let ast::Expr::PathExpr(path) = call.expr()? else {
            return None;
        };
        let spelling = path.syntax().text().to_string();
        let core = spelling.contains("core::iter::Empty");
        (spelling.ends_with("::default") && (spelling.contains("std::iter::Empty") || core))
            .then_some(Self {
                range: node.text_range(),
                core,
            })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.range, Want::Type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(facts.type_of(crate::span(self.range)), Some(Type::Adt { origin: Origin::Builtin, path, .. }) if path.starts_with("iter::") && path.ends_with("::Empty"))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: if self.core {
                    "`core::iter::empty()` is the more idiomatic way"
                } else {
                    "`std::iter::empty()` is the more idiomatic way"
                },
            })
    }
}

#[cfg(test)]
#[path = "tests/default_instead_of_iter_empty.rs"]
mod tests;
